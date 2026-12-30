use super::state::EditorState;
use pulse_core::{
    graph::Graph, node::NodePosition, project::PinMode, value::Value, variable::Variable,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NodeInstance {
    pub(crate) id: Uuid,
    pub(crate) type_id: String,
    #[serde(default)]
    pub(crate) variable_id: Option<Uuid>,
    #[serde(default)]
    pub(crate) pin_groups: pulse_core::pin_group::PinGroups,
    pub(crate) label: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) position: NodePosition,
    pub(crate) values: HashMap<String, Value>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GraphConnection {
    pub(crate) id: Uuid,
    pub(crate) source: Uuid,
    pub(crate) source_handle: String,
    pub(crate) target: Uuid,
    pub(crate) target_handle: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GraphSnapshot {
    id: Uuid,
    project_path: Option<PathBuf>,
    project: ProjectSnapshot,
    variable_node_definitions: Vec<crate::catalog::CatalogEntry>,
    pub(crate) variables: Vec<Variable>,
    pub(crate) nodes: Vec<NodeInstance>,
    pub(crate) edges: Vec<GraphConnection>,
    can_undo: bool,
    can_redo: bool,
    dirty: bool,
    diagnostics: Vec<crate::diagnostics::Diagnostic>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectSnapshot {
    name: String,
    board_id: &'static str,
    board_name: &'static str,
    pins: Vec<BoardPin>,
    serial_baud_rate: Option<u32>,
    default_serial_baud_rate: u32,
}

#[derive(Serialize)]
pub(crate) struct BoardPin {
    id: String,
    number: u16,
    label: String,
    capabilities: Vec<String>,
    modes: Vec<PinMode>,
    mode: PinMode,
    name: Option<String>,
}

impl From<&EditorState> for GraphSnapshot {
    fn from(state: &EditorState) -> Self {
        let mut snapshot = Self::from(&state.graph);
        snapshot.project_path = state.project_path.clone();
        snapshot.can_undo = !state.undo.is_empty();
        snapshot.can_redo = !state.redo.is_empty();
        snapshot.dirty = state.graph != state.saved;
        snapshot.diagnostics = crate::diagnostics::collect(&state.graph);
        snapshot
    }
}

impl From<&Graph> for GraphSnapshot {
    fn from(graph: &Graph) -> Self {
        let board = graph.project().board().expect("valid project board");
        let mut nodes: Vec<_> = graph
            .nodes()
            .map(|node| NodeInstance {
                id: node.id(),
                type_id: node.node_type().to_owned(),
                variable_id: node.variable_id(),
                pin_groups: node.pin_groups().clone(),
                label: node.label().map(str::to_owned),
                enabled: node.enabled(),
                position: NodePosition {
                    x: node.position().x,
                    y: node.position().y,
                },
                values: node.values().clone(),
            })
            .collect();
        nodes.sort_by_key(|node| node.id);
        let edges = graph
            .connections()
            .map(|edge| GraphConnection {
                id: edge.id(),
                source: edge.from_node(),
                source_handle: edge.from_port().to_owned(),
                target: edge.to_node(),
                target_handle: edge.to_port().to_owned(),
            })
            .collect();
        Self {
            id: graph.id(),
            project_path: None,
            project: ProjectSnapshot {
                name: graph.name().to_owned(),
                board_id: &board.id,
                board_name: &board.name,
                serial_baud_rate: graph.project().serial_baud_rate(),
                default_serial_baud_rate: board.serial.baud_rate,
                pins: board
                    .pins
                    .iter()
                    .map(|pin| BoardPin {
                        id: pin.id.clone(),
                        number: pin.number,
                        label: pin.label.clone(),
                        capabilities: pin.capabilities.clone(),
                        modes: [
                            PinMode::Unused,
                            PinMode::Input,
                            PinMode::Output,
                            PinMode::InputPullup,
                        ]
                        .into_iter()
                        .filter(|mode| pin.supports_mode(*mode))
                        .collect(),
                        name: graph.project().pin_name(&pin.id).map(str::to_owned),
                        mode: graph.project().pin_mode(&pin.id).unwrap_or(PinMode::Unused),
                    })
                    .collect(),
            },
            variable_node_definitions: crate::catalog::variable_definitions(graph),
            variables: graph.variables().to_vec(),
            nodes,
            edges,
            can_undo: false,
            can_redo: false,
            dirty: false,
            diagnostics: Vec::new(),
        }
    }
}
