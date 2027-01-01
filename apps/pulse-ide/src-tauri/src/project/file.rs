use crate::graph::{GraphConnection, NodeInstance};
use pulse_core::{
    graph::{Graph, GraphComment, Routine, RoutineParameter, RoutinePortNode, RoutineSignature},
    project::{ProjectFolder, ProjectFolderSection, ProjectPin},
    variable::{Variable, VariableType},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ProjectFile {
    format_version: u32,
    name: String,
    board_id: String,
    #[serde(default)]
    serial_baud_rate: Option<u32>,
    pins: BTreeMap<String, ProjectPin>,
    #[serde(default)]
    variables: Vec<Variable>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    folders: Vec<ProjectFolder>,
    graph: ProjectGraph,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    functions: Vec<RoutineFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    events: Vec<RoutineFile>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RoutineFile {
    signature: SavedSignature,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    graph: Option<ProjectGraph>,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum SavedSignature {
    Current(RoutineSignature),
    SingleResult(SingleResultSignature),
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SingleResultSignature {
    id: Uuid,
    name: String,
    folder_id: Option<Uuid>,
    parameters: Vec<RoutineParameter>,
    section: ProjectFolderSection,
    return_type: Option<VariableType>,
}

impl SavedSignature {
    fn into_current(self, old_result_ports: &mut BTreeMap<Uuid, String>) -> RoutineSignature {
        match self {
            Self::Current(signature) => signature,
            Self::SingleResult(saved) => {
                let outputs = saved.return_type.map(|data_type| {
                    let mut id = saved.id;
                    while saved.parameters.iter().any(|pin| pin.id == id) {
                        id = Uuid::from_u128(id.as_u128().wrapping_add(1));
                    }
                    old_result_ports.insert(saved.id, id.to_string());
                    RoutineParameter {
                        id,
                        name: "Result".to_owned(),
                        data_type,
                    }
                });
                RoutineSignature {
                    id: saved.id,
                    name: saved.name,
                    folder_id: saved.folder_id,
                    parameters: saved.parameters,
                    section: saved.section,
                    outputs: outputs.into_iter().collect(),
                    execution: false,
                    event_processing: None,
                }
            }
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProjectGraph {
    id: Uuid,
    nodes: Vec<NodeInstance>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    comments: Vec<GraphComment>,
    connections: Vec<GraphConnection>,
}

impl From<&Graph> for ProjectFile {
    fn from(graph: &Graph) -> Self {
        let routines = |section| {
            graph
                .routines()
                .iter()
                .filter(|routine| routine.signature.section == section)
                .map(|routine| RoutineFile {
                    signature: SavedSignature::Current(routine.signature.clone()),
                    graph: (!routine.signature.is_event()
                        || routine.signature.event_processing.is_some())
                    .then(|| ProjectGraph::from(&routine.graph)),
                })
                .collect()
        };
        Self {
            format_version: 1,
            name: graph.name().to_owned(),
            board_id: graph.project().board_id().to_owned(),
            serial_baud_rate: graph.project().serial_baud_rate(),
            pins: graph
                .project()
                .pins()
                .map(|(id, pin)| (id.to_owned(), pin.clone()))
                .collect(),
            variables: graph.variables().to_vec(),
            folders: graph.project().folders().to_vec(),
            graph: ProjectGraph::from(graph),
            functions: routines(ProjectFolderSection::Functions),
            events: routines(ProjectFolderSection::Events),
        }
    }
}

impl ProjectFile {
    pub(super) fn into_graph(self) -> Result<Graph, String> {
        if self.format_version != 1 {
            return Err(format!(
                "Unsupported project format version: {}",
                self.format_version
            ));
        }
        let mut main = self.graph;
        let mut graph = Graph::with_board(self.name, &self.board_id)
            .map_err(|error| error.to_string())?
            .with_id(main.id);
        graph
            .set_serial_baud_rate(self.serial_baud_rate)
            .map_err(|error| error.to_string())?;
        for variable in self.variables {
            graph
                .add_variable(variable)
                .map_err(|error| error.to_string())?;
        }
        graph
            .set_project_folders(self.folders)
            .map_err(|error| error.to_string())?;
        for (id, pin) in self.pins {
            if pin.name.as_ref().is_some_and(|name| name.trim().is_empty()) {
                return Err(format!("Invalid name for pin {id}"));
            }
            graph
                .set_pin_mode(&id, pin.mode)
                .map_err(|error| error.to_string())?;
            if let Some(name) = pin.name {
                graph
                    .set_pin_name(&id, name)
                    .map_err(|error| error.to_string())?;
            }
        }
        let mut old_result_ports = BTreeMap::new();
        let routines: Vec<_> = self
            .functions
            .into_iter()
            .map(|routine| (routine, ProjectFolderSection::Functions))
            .chain(
                self.events
                    .into_iter()
                    .map(|routine| (routine, ProjectFolderSection::Events)),
            )
            .map(|(routine, section)| {
                (
                    routine.signature.into_current(&mut old_result_ports),
                    routine.graph,
                    section,
                )
            })
            .collect();
        let signatures: Vec<_> = routines
            .iter()
            .map(|(signature, _, _)| signature.clone())
            .collect();
        for (signature, body_file, section) in routines {
            if signature.section != section {
                return Err("Routine is in the wrong project section".to_owned());
            }
            let mut body = Graph::with_board(&signature.name, &self.board_id)
                .map_err(|error| error.to_string())?
                .with_id(signature.id);
            body.inherit_project_context(graph.project(), graph.variables())
                .map_err(|error| error.to_string())?;
            if let Some(body_file) = body_file {
                if body_file.id != signature.id {
                    return Err("Invalid routine graph ID".to_owned());
                }
                if signature.is_event() && signature.event_processing.is_none() {
                    main.append_event_handler(body_file)?;
                } else {
                    body_file.populate(&mut body, &signatures, &old_result_ports)?;
                }
            } else if !signature.is_event() || signature.event_processing.is_some() {
                return Err("Routine graph is missing".to_owned());
            }
            graph
                .add_routine(Routine {
                    signature,
                    graph: body,
                })
                .map_err(|error| error.to_string())?;
        }
        main.populate(&mut graph, &signatures, &old_result_ports)?;
        Ok(graph)
    }
}

impl From<&Graph> for ProjectGraph {
    fn from(graph: &Graph) -> Self {
        Self {
            id: graph.id(),
            nodes: NodeInstance::from_graph(graph),
            comments: graph.comments().to_vec(),
            connections: GraphConnection::from_graph(graph),
        }
    }
}

impl ProjectGraph {
    fn append_event_handler(&mut self, mut handler: Self) -> Result<(), String> {
        if handler.nodes.is_empty() && handler.comments.is_empty() && handler.connections.is_empty()
        {
            return Ok(());
        }
        fn reserve(used: &mut BTreeSet<Uuid>, mut id: Uuid) -> Uuid {
            while !used.insert(id) {
                id = Uuid::new_v4();
            }
            id
        }
        let bottom = self
            .nodes
            .iter()
            .map(|node| node.position.y + 150.0)
            .chain(
                self.comments
                    .iter()
                    .map(|comment| comment.position.y + comment.height),
            )
            .reduce(f32::max);
        let top = handler
            .nodes
            .iter()
            .map(|node| node.position.y)
            .chain(handler.comments.iter().map(|comment| comment.position.y))
            .reduce(f32::min)
            .unwrap_or_default();
        let offset = bottom.map_or(0.0, |bottom| bottom + 120.0 - top);

        let mut nodes = self.nodes.iter().map(|node| node.id).collect();
        let mut ids = BTreeMap::new();
        for node in &mut handler.nodes {
            let id = reserve(&mut nodes, node.id);
            if ids.insert(node.id, id).is_some() {
                return Err("Duplicate node ID in event handler".to_owned());
            }
            node.id = id;
            if RoutinePortNode::parse(&node.type_id) == Some((RoutinePortNode::Inputs, handler.id))
            {
                node.type_id = RoutinePortNode::On.type_id(handler.id);
            }
            node.position.y += offset;
        }
        let mut comments = self.comments.iter().map(|comment| comment.id).collect();
        for comment in &mut handler.comments {
            comment.id = reserve(&mut comments, comment.id);
            comment.position.y += offset;
        }
        let mut edges = self.connections.iter().map(|edge| edge.id).collect();
        let mut points = self
            .connections
            .iter()
            .flat_map(|edge| edge.route.iter().map(|point| point.id))
            .collect();
        let mut point_ids = BTreeMap::new();
        for edge in &mut handler.connections {
            edge.id = reserve(&mut edges, edge.id);
            edge.source = *ids
                .get(&edge.source)
                .ok_or("Event connection source is missing")?;
            edge.target = *ids
                .get(&edge.target)
                .ok_or("Event connection target is missing")?;
            for point in &mut edge.route {
                point.id = *point_ids
                    .entry(point.id)
                    .or_insert_with(|| reserve(&mut points, point.id));
                point.position.y += offset;
            }
        }
        self.nodes.extend(handler.nodes);
        self.comments.extend(handler.comments);
        self.connections.extend(handler.connections);
        Ok(())
    }

    fn populate(
        self,
        graph: &mut Graph,
        signatures: &[RoutineSignature],
        old_result_ports: &BTreeMap<Uuid, String>,
    ) -> Result<(), String> {
        let board = graph.project().board().expect("valid project board");
        for instance in self.nodes {
            graph
                .add_node(instance.into_node(board, signatures)?)
                .map_err(|error| error.to_string())?;
        }
        for comment in self.comments {
            graph
                .add_comment(comment)
                .map_err(|error| error.to_string())?;
        }
        let old_result_port = |graph: &Graph, id, expected_role| {
            let (role, routine) = RoutinePortNode::parse(graph.get_node(id)?.node_type())?;
            old_result_ports
                .get(&routine)
                .filter(|_| role == expected_role)
        };
        for mut connection in self.connections {
            if connection.source_handle == "result"
                && let Some(port) = old_result_port(graph, connection.source, RoutinePortNode::Call)
            {
                connection.source_handle.clone_from(port);
            }
            if connection.target_handle == "result"
                && let Some(port) =
                    old_result_port(graph, connection.target, RoutinePortNode::Return)
            {
                connection.target_handle.clone_from(port);
            }
            connection.add_to(graph)?;
        }
        Ok(())
    }
}

pub(super) fn deserialize(data: &[u8]) -> Result<Graph, String> {
    let project: ProjectFile =
        serde_json::from_slice(data).map_err(|error| format!("Invalid project file: {error}"))?;
    project.into_graph()
}

pub(super) fn serialize(graph: &Graph) -> Result<Vec<u8>, String> {
    let mut data =
        serde_json::to_vec_pretty(&ProjectFile::from(graph)).map_err(|error| error.to_string())?;
    data.push(b'\n');
    Ok(data)
}
