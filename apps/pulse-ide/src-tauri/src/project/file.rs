use crate::graph::{GraphConnection, NodeInstance};
use pulse_core::variable::Variable;
use pulse_core::{
    graph::{Graph, GraphComment, Routine, RoutineSignature},
    project::{ProjectFolder, ProjectFolderSection, ProjectPin},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    signature: RoutineSignature,
    graph: ProjectGraph,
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
                    signature: routine.signature.clone(),
                    graph: ProjectGraph::from(&routine.graph),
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
        let mut graph = Graph::with_board(self.name, &self.board_id)
            .map_err(|error| error.to_string())?
            .with_id(self.graph.id);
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
        let signatures: Vec<_> = self
            .functions
            .iter()
            .chain(&self.events)
            .map(|routine| routine.signature.clone())
            .collect();
        let routines = self
            .functions
            .into_iter()
            .map(|routine| (routine, ProjectFolderSection::Functions))
            .chain(
                self.events
                    .into_iter()
                    .map(|routine| (routine, ProjectFolderSection::Events)),
            );
        for (routine, section) in routines {
            if routine.signature.section != section {
                return Err("Routine is in the wrong project section".to_owned());
            }
            let mut body = Graph::with_board(&routine.signature.name, &self.board_id)
                .map_err(|error| error.to_string())?
                .with_id(routine.graph.id);
            if section == ProjectFolderSection::Events {
                body.inherit_event_context(graph.project(), graph.variables())
                    .map_err(|error| error.to_string())?;
            }
            routine.graph.populate(&mut body, &signatures)?;
            graph
                .add_routine(Routine {
                    signature: routine.signature,
                    graph: body,
                })
                .map_err(|error| error.to_string())?;
        }
        self.graph.populate(&mut graph, &signatures)?;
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
    fn populate(self, graph: &mut Graph, signatures: &[RoutineSignature]) -> Result<(), String> {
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
        for connection in self.connections {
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
