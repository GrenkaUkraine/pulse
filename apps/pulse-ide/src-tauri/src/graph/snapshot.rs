use super::{
    records::{GraphConnection, NodeInstance},
    state::EditorState,
};
use crate::ipc_value::{IpcValue, IpcVariable};
use pulse_core::{
    graph::{Graph, GraphComment, RoutinePortNode, RoutineSignature},
    project::{PinMode, ProjectFolder},
};
use serde::Serialize;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GraphSnapshot {
    id: Uuid,
    project_path: Option<PathBuf>,
    active_routine: Option<Uuid>,
    routines: Vec<RoutineSignature>,
    routine_node_definitions: Vec<crate::catalog::CatalogEntry>,
    project: ProjectSnapshot,
    variable_node_definitions: Vec<crate::catalog::CatalogEntry>,
    variables: Vec<IpcVariable>,
    nodes: Vec<NodeInstance<IpcValue>>,
    edges: Vec<GraphConnection>,
    comments: Vec<GraphComment>,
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
    folders: Vec<ProjectFolder>,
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
        snapshot.active_routine = state.active_routine;
        if let Some(routine) = state.active_routine.and_then(|id| state.graph.routine(id)) {
            snapshot.nodes = NodeInstance::from_graph(&routine.graph);
            snapshot.edges = GraphConnection::from_graph(&routine.graph);
            snapshot.comments = routine.graph.comments().to_vec();
            if !routine.signature.is_event() && !routine.signature.execution {
                snapshot.variables.clear();
                snapshot.variable_node_definitions.clear();
            }
            for role in routine.signature.boundary_roles().chain(
                routine
                    .signature
                    .processes_event()
                    .then_some(RoutinePortNode::Emit),
            ) {
                snapshot
                    .routine_node_definitions
                    .push(crate::catalog::CatalogEntry::from(
                        pulse_nodes::routines::definition(&routine.signature, role),
                    ));
            }
        }
        snapshot.project_path = state.project_path.clone();
        snapshot.can_undo = !state.undo.is_empty();
        snapshot.can_redo = !state.redo.is_empty();
        snapshot.dirty = state.graph != state.saved;
        snapshot.diagnostics = state.diagnostics().to_vec();
        snapshot
    }
}

impl From<&Graph> for GraphSnapshot {
    fn from(graph: &Graph) -> Self {
        let board = graph.project().board().expect("valid project board");
        Self {
            id: graph.id(),
            project_path: None,
            active_routine: None,
            routines: graph
                .routines()
                .iter()
                .map(|routine| routine.signature.clone())
                .collect(),
            routine_node_definitions: graph
                .routines()
                .iter()
                .filter(|routine| routine.signature.is_callable())
                .flat_map(|routine| {
                    std::iter::once(RoutinePortNode::Call)
                        .chain(routine.signature.is_event().then_some(RoutinePortNode::On))
                        .map(|role| {
                            crate::catalog::CatalogEntry::from(pulse_nodes::routines::definition(
                                &routine.signature,
                                role,
                            ))
                        })
                })
                .collect(),
            project: ProjectSnapshot {
                name: graph.name().to_owned(),
                board_id: &board.id,
                board_name: &board.name,
                serial_baud_rate: graph.project().serial_baud_rate(),
                default_serial_baud_rate: board.serial.baud_rate,
                folders: graph.project().folders().to_vec(),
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
            variables: graph.variables().iter().map(IpcVariable::from).collect(),
            nodes: NodeInstance::from_graph(graph),
            edges: GraphConnection::from_graph(graph),
            comments: graph.comments().to_vec(),
            can_undo: false,
            can_redo: false,
            dirty: false,
            diagnostics: Vec::new(),
        }
    }
}
