use pulse_core::variable::{Variable, VariableOperation, VariableType};
use pulse_core::{board::BoardDefinition, project::PinMode};
use pulse_core::{graph::Graph, node::NodePosition, value::Value};
use pulse_nodes::catalog;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{Manager, State};
use uuid::Uuid;

pub(crate) struct GraphState(Mutex<EditorState>);

impl GraphState {
    pub(crate) fn create_project(
        &self,
        name: &str,
        location: &Path,
        board_id: &str,
    ) -> Result<(), String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        let (graph, path) = crate::project::create(name, location, board_id)?;
        editor.saved = graph.clone();
        editor.graph = graph;
        editor.project_path = Some(path);
        editor.undo.clear();
        editor.redo.clear();
        Ok(())
    }

    pub(crate) fn open_project(&self, path: &Path) -> Result<GraphSnapshot, String> {
        let (graph, path) = crate::project::open(path)?;
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        editor.saved = graph.clone();
        editor.graph = graph;
        editor.project_path = Some(path);
        editor.undo.clear();
        editor.redo.clear();
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn save_project(
        &self,
        graph_id: Uuid,
        path: Option<PathBuf>,
    ) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if editor.graph.id() != graph_id {
            return Err("The active project has changed".to_owned());
        }
        let path = path
            .or_else(|| editor.project_path.clone())
            .ok_or_else(|| "Choose a project file before saving".to_owned())?;
        crate::project::save(&editor.graph, &path)?;
        let path = std::fs::canonicalize(&path).map_err(|error| error.to_string())?;
        editor.project_path = Some(path);
        editor.saved = editor.graph.clone();
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn close_project(&self) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        *editor = EditorState::default();
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn project_context(&self) -> Result<(Graph, PathBuf), String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        let path = editor
            .project_path
            .clone()
            .ok_or_else(|| "Create or open a project first".to_owned())?;
        Ok((editor.graph.clone(), path))
    }

    pub(crate) fn board(&self) -> Result<&'static BoardDefinition, String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        editor
            .graph
            .project()
            .board()
            .ok_or_else(|| "Project board is unavailable".to_owned())
    }
}

struct EditorState {
    graph: Graph,
    saved: Graph,
    project_path: Option<PathBuf>,
    undo: VecDeque<Graph>,
    redo: Vec<Graph>,
}

impl Default for EditorState {
    fn default() -> Self {
        let graph = Graph::new("Untitled").expect("valid graph name");
        Self {
            saved: graph.clone(),
            graph,
            project_path: None,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }
}

impl Default for GraphState {
    fn default() -> Self {
        Self(Mutex::new(EditorState::default()))
    }
}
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

#[derive(Deserialize)]
pub(crate) struct NodeMove {
    id: Uuid,
    position: NodePosition,
}

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum GraphAction {
    AddGroupPin {
        node_id: Uuid,
        group_id: String,
    },
    RemoveGroupPin {
        node_id: Uuid,
        group_id: String,
        port_id: String,
    },
    CreateVariable {
        variable: Variable,
    },
    UpdateVariable {
        variable_id: Uuid,
        name: Option<String>,
        data_type: Option<VariableType>,
        initial_value: Option<Value>,
    },
    DeleteVariable {
        variable_id: Uuid,
    },
    CreateVariableNode {
        variable_id: Uuid,
        operation: VariableOperation,
        position: NodePosition,
    },
    SetSerialBaudRate {
        baud_rate: Option<u32>,
    },
    SetPinName {
        pin: String,
        name: String,
    },
    SetProjectName {
        name: String,
    },
    SetPinMode {
        pin: String,
        mode: PinMode,
    },
    SetLabel {
        node_id: Uuid,
        label: String,
    },
    SetEnabled {
        node_id: Uuid,
        enabled: bool,
    },
    Undo,
    Redo,
    CreateNode {
        type_id: String,
        position: NodePosition,
    },
    MoveNodes {
        nodes: Vec<NodeMove>,
    },
    SetValue {
        node_id: Uuid,
        port_id: String,
        value: Value,
    },
    DeleteElements {
        node_ids: Vec<Uuid>,
        edge_ids: Vec<Uuid>,
    },
    Connect {
        source: Uuid,
        source_handle: String,
        target: Uuid,
        target_handle: String,
    },
    Disconnect {
        edge_id: Uuid,
    },
}

fn validate_position(position: &NodePosition) -> Result<(), String> {
    if position.x.is_finite() && position.y.is_finite() {
        Ok(())
    } else {
        Err("Node coordinates must be finite numbers".to_owned())
    }
}

#[tauri::command]
pub(crate) fn get_graph(state: State<'_, GraphState>) -> Result<GraphSnapshot, String> {
    let graph = state
        .0
        .lock()
        .map_err(|_| "Graph state is unavailable".to_owned())?;
    Ok(GraphSnapshot::from(&*graph))
}

#[tauri::command]
pub(crate) fn apply_graph_action(
    action: GraphAction,
    state: State<'_, GraphState>,
    app: tauri::AppHandle,
) -> Result<GraphSnapshot, String> {
    let serial = app.state::<crate::serial_monitor::SerialMonitorState>();
    let _control = if matches!(
        action,
        GraphAction::SetSerialBaudRate { .. } | GraphAction::Undo | GraphAction::Redo
    ) {
        Some(serial.lock()?)
    } else {
        None
    };
    let mut editor = state
        .0
        .lock()
        .map_err(|_| "Graph state is unavailable".to_owned())?;
    let previous_baud_rate = editor.graph.project().resolved_serial_baud_rate();
    match action {
        GraphAction::Undo => {
            if let Some(previous) = editor.undo.pop_back() {
                let current = std::mem::replace(&mut editor.graph, previous);
                editor.redo.push(current);
            }
        }
        GraphAction::Redo => {
            if let Some(next) = editor.redo.pop() {
                let current = std::mem::replace(&mut editor.graph, next);
                editor.undo.push_back(current);
            }
        }
        action => {
            let previous = editor.graph.clone();
            if let Err(error) = apply_edit(&mut editor.graph, action) {
                editor.graph = previous;
                return Err(error);
            }
            if editor.graph != previous {
                editor.undo.push_back(previous);
                if editor.undo.len() > 100 {
                    editor.undo.pop_front();
                }
                editor.redo.clear();
            }
        }
    }
    let changed = previous_baud_rate != editor.graph.project().resolved_serial_baud_rate();
    let snapshot = GraphSnapshot::from(&*editor);
    drop(editor);
    if changed {
        serial.stop(&app)?;
    }
    Ok(snapshot)
}

fn apply_edit(graph: &mut Graph, action: GraphAction) -> Result<(), String> {
    match action {
        GraphAction::AddGroupPin { node_id, group_id } => {
            edit_group_pin(graph, node_id, &group_id, None)?
        }
        GraphAction::RemoveGroupPin {
            node_id,
            group_id,
            port_id,
        } => edit_group_pin(graph, node_id, &group_id, Some(&port_id))?,
        GraphAction::CreateVariable { variable } => graph
            .add_variable(variable)
            .map_err(|error| error.to_string())?,
        GraphAction::UpdateVariable {
            variable_id,
            name,
            data_type,
            initial_value,
        } => {
            let old = graph
                .variable(variable_id)
                .ok_or_else(|| "Variable does not exist".to_owned())?;
            let data_type = data_type.unwrap_or(old.data_type());
            let value = initial_value.unwrap_or_else(|| {
                if data_type == old.data_type() {
                    old.initial_value().clone()
                } else {
                    data_type.default_value()
                }
            });
            let variable = Variable::new(
                variable_id,
                name.unwrap_or_else(|| old.name().to_owned()),
                data_type,
                value,
            )
            .map_err(|error| error.to_string())?;
            graph
                .update_variable(variable)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::DeleteVariable { variable_id } => graph
            .remove_variable(variable_id)
            .map_err(|error| error.to_string())?,
        GraphAction::CreateVariableNode {
            variable_id,
            operation,
            position,
        } => {
            validate_position(&position)?;
            let variable = graph
                .variable(variable_id)
                .ok_or_else(|| "Variable does not exist".to_owned())?;
            let node = variable
                .instantiate(operation, position)
                .map_err(|error| error.to_string())?;
            graph.add_node(node).map_err(|error| error.to_string())?;
        }
        GraphAction::SetSerialBaudRate { baud_rate } => graph
            .set_serial_baud_rate(baud_rate)
            .map_err(|error| error.to_string())?,
        GraphAction::SetLabel { node_id, label } => {
            let label = if label.trim().is_empty() {
                None
            } else {
                Some(label)
            };
            graph
                .set_node_label(node_id, label)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::SetEnabled { node_id, enabled } => {
            graph
                .set_node_enabled(node_id, enabled)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::SetPinName { pin, name } => graph
            .set_pin_name(&pin, name)
            .map_err(|error| error.to_string())?,
        GraphAction::SetProjectName { name } => graph
            .set_project_name(name)
            .map_err(|error| error.to_string())?,
        GraphAction::SetPinMode { pin, mode } => graph
            .set_pin_mode(&pin, mode)
            .map_err(|error| error.to_string())?,
        GraphAction::Undo | GraphAction::Redo => return Err("Invalid graph edit".to_owned()),
        GraphAction::CreateNode { type_id, position } => {
            validate_position(&position)?;
            let node = catalog::create(&type_id, position).map_err(|error| error.to_string())?;
            graph.add_node(node).map_err(|error| error.to_string())?;
        }
        GraphAction::MoveNodes { nodes } => {
            for movement in &nodes {
                validate_position(&movement.position)?;
                if graph.get_node(movement.id).is_none() {
                    return Err(format!("Node {} does not exist", movement.id));
                }
            }
            for movement in nodes {
                graph
                    .set_node_position(movement.id, movement.position)
                    .map_err(|error| error.to_string())?;
            }
        }
        GraphAction::SetValue {
            node_id,
            port_id,
            value,
        } => {
            graph
                .set_node_value(node_id, &port_id, value)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::DeleteElements { node_ids, edge_ids } => {
            for id in edge_ids {
                graph.disconnect(id);
            }
            for id in node_ids {
                graph.remove_node(id);
            }
        }
        GraphAction::Connect {
            source,
            source_handle,
            target,
            target_handle,
        } => {
            graph
                .connect_or_replace(source, &source_handle, target, &target_handle)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::Disconnect { edge_id } => {
            graph.disconnect(edge_id);
        }
    }
    Ok(())
}

fn edit_group_pin(
    graph: &mut Graph,
    node_id: Uuid,
    group_id: &str,
    removed: Option<&str>,
) -> Result<(), String> {
    let old = graph
        .get_node(node_id)
        .ok_or_else(|| "Node does not exist".to_owned())?;
    let definition = catalog::find(old.node_type())
        .ok_or_else(|| "Node definition is unavailable".to_owned())?;
    let group = definition
        .pin_groups
        .iter()
        .find(|group| group.id == group_id)
        .ok_or_else(|| "Unknown pin group".to_owned())?;
    let mut groups = if old.pin_groups().is_empty() {
        definition.initial_groups()
    } else {
        old.pin_groups().clone()
    };
    let pins = groups
        .get_mut(group_id)
        .ok_or_else(|| "Missing pin group".to_owned())?;
    if let Some(port) = removed {
        if pins.len() <= group.min_count {
            return Err("Cannot remove the minimum required inputs".to_owned());
        }
        let index = pins
            .iter()
            .position(|pin| pin.id == port)
            .ok_or_else(|| "Input does not belong to this group".to_owned())?;
        pins.remove(index);
    } else {
        if group.max_count.is_some_and(|max| pins.len() >= max) {
            return Err("Maximum number of inputs reached".to_owned());
        }
        pins.push(pulse_core::pin_group::InstancePin {
            id: Uuid::new_v4().to_string(),
            title: None,
        });
    }
    let mut replacement = definition
        .instantiate_groups(old.position().clone(), groups)
        .map_err(|error| error.to_string())?
        .with_id(node_id);
    replacement
        .set_label(old.label().map(str::to_owned))
        .map_err(|error| error.to_string())?;
    replacement.set_enabled(old.enabled());
    for (id, value) in old.values() {
        if replacement.get_port(id).is_some() {
            replacement
                .set_value(id, value.clone())
                .map_err(|error| error.to_string())?;
        }
    }
    graph
        .replace_node(replacement)
        .map_err(|error| error.to_string())
}
