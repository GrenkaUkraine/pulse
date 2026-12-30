use crate::graph::{GraphConnection, GraphSnapshot, NodeInstance};
use pulse_core::variable::Variable;
use pulse_core::{graph::Graph, project::ProjectPin};
use pulse_nodes::catalog;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProjectFile {
    format_version: u32,
    name: String,
    board_id: String,
    #[serde(default)]
    serial_baud_rate: Option<u32>,
    pins: BTreeMap<String, ProjectPin>,
    #[serde(default)]
    variables: Vec<Variable>,
    graph: ProjectGraph,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProjectGraph {
    id: Uuid,
    nodes: Vec<NodeInstance>,
    connections: Vec<GraphConnection>,
}

impl From<&Graph> for ProjectFile {
    fn from(graph: &Graph) -> Self {
        let snapshot = GraphSnapshot::from(graph);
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
            graph: ProjectGraph {
                id: graph.id(),
                nodes: snapshot.nodes,
                connections: snapshot.edges,
            },
        }
    }
}

impl ProjectFile {
    fn into_graph(self) -> Result<Graph, String> {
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
        let board = graph.project().board().expect("valid project board");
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
        for instance in self.graph.nodes {
            if !instance.position.x.is_finite() || !instance.position.y.is_finite() {
                return Err("Node coordinates must be finite numbers".to_owned());
            }
            let definition = catalog::find(&instance.type_id)
                .ok_or_else(|| format!("Unknown node type: {}", instance.type_id))?;
            if definition
                .requirements
                .as_ref()
                .is_some_and(|requirements| !requirements.matches(board))
            {
                return Err(format!(
                    "Node {} is not available for this board",
                    instance.type_id
                ));
            }
            let mut node = definition
                .instantiate_groups(
                    instance.position,
                    if instance.pin_groups.is_empty() {
                        definition.initial_groups()
                    } else {
                        instance.pin_groups
                    },
                )
                .map_err(|error| error.to_string())?
                .with_id(instance.id);
            if let Some(variable_id) = instance.variable_id {
                node = node.with_variable(variable_id);
            }
            node.set_label(instance.label)
                .map_err(|error| error.to_string())?;
            node.set_enabled(instance.enabled);
            for (id, value) in instance.values {
                node.set_value(&id, value)
                    .map_err(|error| error.to_string())?;
            }
            graph.add_node(node).map_err(|error| error.to_string())?;
        }
        for connection in self.graph.connections {
            graph
                .connect_with_id(
                    connection.id,
                    connection.source,
                    &connection.source_handle,
                    connection.target,
                    &connection.target_handle,
                )
                .map_err(|error| error.to_string())?;
        }
        Ok(graph)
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
