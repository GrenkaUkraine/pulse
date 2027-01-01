use super::{GraphConnection, NodeInstance, pin_groups::edit_group_pin};
use crate::ipc_value::{IpcValue, IpcVariable};
use pulse_core::{
    graph::{Graph, GraphComment, RoutinePortNode, RoutineSignature, RoutineUsage},
    node::{Node, NodePosition},
    port::PortDirection,
    project::{PinMode, ProjectFolder},
    variable::{Variable, VariableOperation, VariableStorage, VariableType},
};
use serde::Deserialize;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Deserialize)]
pub(crate) struct NodeMove {
    id: Uuid,
    position: NodePosition,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NewNodeConnection {
    node_id: Uuid,
    port_id: String,
    new_port_id: String,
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
        variable: IpcVariable,
    },
    UpdateVariable {
        variable_id: Uuid,
        name: Option<String>,
        data_type: Option<VariableType>,
        storage: Option<VariableStorage>,
        initial_value: Option<IpcValue>,
    },
    DeleteVariable {
        variable_id: Uuid,
    },
    CreateVariableNode {
        variable_id: Uuid,
        operation: VariableOperation,
        position: NodePosition,
        connection: Option<NewNodeConnection>,
    },
    RebindVariableNode {
        node_id: Uuid,
        variable_id: Uuid,
    },
    SetSerialBaudRate {
        baud_rate: Option<u32>,
    },
    SetPinName {
        pin: String,
        name: String,
    },
    CreateRoutine {
        signature: RoutineSignature,
    },
    UpdateRoutine {
        signature: RoutineSignature,
    },
    DeleteRoutine {
        graph_id: Uuid,
        id: Uuid,
        expected: RoutineUsage,
    },
    DeleteProjectFolder {
        graph_id: Uuid,
        id: Uuid,
    },
    AddProjectFolder {
        folder: ProjectFolder,
    },
    RenameProjectFolder {
        id: Uuid,
        name: String,
    },
    MoveProjectFolder {
        id: Uuid,
        parent_id: Option<Uuid>,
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
        connection: Option<NewNodeConnection>,
    },
    PasteElements {
        nodes: Vec<NodeInstance<IpcValue>>,
        edges: Vec<GraphConnection>,
    },
    AddComment {
        comment: GraphComment,
    },
    RenameComment {
        id: Uuid,
        title: String,
    },
    MoveComment {
        id: Uuid,
        position: NodePosition,
        node_ids: HashSet<Uuid>,
    },
    ResizeComment {
        id: Uuid,
        width: f32,
        height: f32,
    },
    RemoveComment {
        id: Uuid,
    },
    MoveNodes {
        nodes: Vec<NodeMove>,
    },
    SetValue {
        node_id: Uuid,
        port_id: String,
        value: IpcValue,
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
    AddWirePoint {
        edge_id: Uuid,
        index: usize,
        position: NodePosition,
    },
    MoveWirePoint {
        point_id: Uuid,
        position: NodePosition,
    },
    RemoveWirePoint {
        point_id: Uuid,
    },
    BranchWire {
        edge_id: Uuid,
        point_id: Uuid,
        target: Uuid,
        target_handle: String,
    },
    Disconnect {
        edge_id: Uuid,
    },
}

impl GraphAction {
    pub(super) fn is_project_edit(&self) -> bool {
        matches!(
            self,
            Self::CreateRoutine { .. }
                | Self::UpdateRoutine { .. }
                | Self::DeleteRoutine { .. }
                | Self::DeleteProjectFolder { .. }
                | Self::SetProjectName { .. }
                | Self::SetSerialBaudRate { .. }
                | Self::SetPinName { .. }
                | Self::SetPinMode { .. }
                | Self::AddProjectFolder { .. }
                | Self::RenameProjectFolder { .. }
                | Self::MoveProjectFolder { .. }
                | Self::CreateVariable { .. }
                | Self::UpdateVariable { .. }
                | Self::DeleteVariable { .. }
        )
    }

    pub(super) fn affects_diagnostics(&self) -> bool {
        !matches!(
            self,
            Self::MoveNodes { .. }
                | Self::AddComment { .. }
                | Self::RenameComment { .. }
                | Self::MoveComment { .. }
                | Self::ResizeComment { .. }
                | Self::RemoveComment { .. }
                | Self::AddWirePoint { .. }
                | Self::MoveWirePoint { .. }
                | Self::RemoveWirePoint { .. }
                | Self::SetLabel { .. }
                | Self::SetPinName { .. }
                | Self::AddProjectFolder { .. }
                | Self::RenameProjectFolder { .. }
                | Self::MoveProjectFolder { .. }
                | Self::DeleteProjectFolder { .. }
                | Self::SetProjectName { .. }
        )
    }
}

pub(super) fn apply_edit(
    graph: &mut Graph,
    action: GraphAction,
    signatures: &[RoutineSignature],
) -> Result<(), String> {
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
            .add_variable(Variable::try_from(variable).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?,
        GraphAction::UpdateVariable {
            variable_id,
            name,
            data_type,
            storage,
            initial_value,
        } => {
            let old = graph
                .variable(variable_id)
                .ok_or_else(|| "Variable does not exist".to_owned())?;
            let data_type = data_type.unwrap_or(old.data_type());
            let value = initial_value.map(Into::into).unwrap_or_else(|| {
                if data_type == old.data_type() {
                    old.initial_value().clone()
                } else {
                    data_type.default_value()
                }
            });
            let variable = Variable::new_with_storage(
                variable_id,
                name.unwrap_or_else(|| old.name().to_owned()),
                data_type,
                value,
                storage.unwrap_or(old.storage()),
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
            connection,
        } => {
            position.validate().map_err(|error| error.to_string())?;
            let variable = graph
                .variable(variable_id)
                .ok_or_else(|| "Variable does not exist".to_owned())?;
            let node = variable
                .instantiate(operation, position)
                .map_err(|error| error.to_string())?;
            add_new_node(graph, node, connection.as_ref())?;
        }
        GraphAction::RebindVariableNode {
            node_id,
            variable_id,
        } => graph
            .rebind_variable_node(node_id, variable_id)
            .map_err(|error| error.to_string())?,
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
            if graph
                .get_node(node_id)
                .is_some_and(|node| RoutinePortNode::is_boundary(node.node_type()))
            {
                return Err("Graph input and return nodes cannot be disabled".to_owned());
            }
            graph
                .set_node_enabled(node_id, enabled)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::SetPinName { pin, name } => graph
            .set_pin_name(&pin, name)
            .map_err(|error| error.to_string())?,
        GraphAction::CreateRoutine { signature } => super::routines::create(graph, signature)?,
        GraphAction::UpdateRoutine { signature } => super::routines::update(graph, signature)?,
        GraphAction::DeleteRoutine {
            graph_id,
            id,
            expected,
        } => {
            if graph.id() != graph_id {
                return Err("The active project has changed".to_owned());
            }
            graph
                .remove_routine(id, expected)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::DeleteProjectFolder { graph_id, id } => {
            if graph.id() != graph_id {
                return Err("The active project has changed".to_owned());
            }
            graph
                .remove_project_folder(id)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::AddProjectFolder { folder } => graph
            .add_project_folder(folder)
            .map_err(|error| error.to_string())?,
        GraphAction::RenameProjectFolder { id, name } => graph
            .rename_project_folder(id, name)
            .map_err(|error| error.to_string())?,
        GraphAction::MoveProjectFolder { id, parent_id } => graph
            .move_project_folder(id, parent_id)
            .map_err(|error| error.to_string())?,
        GraphAction::SetProjectName { name } => graph
            .set_project_name(name)
            .map_err(|error| error.to_string())?,
        GraphAction::SetPinMode { pin, mode } => graph
            .set_pin_mode(&pin, mode)
            .map_err(|error| error.to_string())?,
        GraphAction::Undo | GraphAction::Redo => return Err("Invalid graph edit".to_owned()),
        GraphAction::CreateNode {
            type_id,
            position,
            connection,
        } => {
            position.validate().map_err(|error| error.to_string())?;
            validate_routine_placement(graph, &type_id, signatures)?;
            let definition = pulse_nodes::routines::resolve(signatures, &type_id)
                .ok_or_else(|| format!("Unknown node type: {type_id}"))?;
            let node = definition
                .instantiate(position)
                .map_err(|error| error.to_string())?;
            add_new_node(graph, node, connection.as_ref())?;
        }
        GraphAction::PasteElements { nodes, edges } => {
            let board = graph
                .project()
                .board()
                .ok_or_else(|| "Project board is unavailable".to_owned())?;
            for node in &nodes {
                validate_routine_placement(graph, &node.type_id, signatures)?;
            }
            let node_ids: HashSet<_> = nodes.iter().map(|node| node.id).collect();
            if edges
                .iter()
                .any(|edge| !node_ids.contains(&edge.source) || !node_ids.contains(&edge.target))
            {
                return Err("Pasted connections must connect pasted nodes".to_owned());
            }
            for instance in nodes {
                graph
                    .add_node(instance.into_node(board, signatures)?)
                    .map_err(|error| error.to_string())?;
            }
            for edge in edges {
                edge.add_to(graph)?;
            }
        }
        GraphAction::AddComment { comment } => graph
            .add_comment(comment)
            .map_err(|error| error.to_string())?,
        GraphAction::RenameComment { id, title } => graph
            .rename_comment(id, &title)
            .map_err(|error| error.to_string())?,
        GraphAction::MoveComment {
            id,
            position,
            node_ids,
        } => graph
            .move_comment(id, position, &node_ids)
            .map_err(|error| error.to_string())?,
        GraphAction::ResizeComment { id, width, height } => graph
            .resize_comment(id, width, height)
            .map_err(|error| error.to_string())?,
        GraphAction::RemoveComment { id } => graph.remove_comment(id),
        GraphAction::MoveNodes { nodes } => {
            for movement in &nodes {
                movement
                    .position
                    .validate()
                    .map_err(|error| error.to_string())?;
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
                .set_node_value(node_id, &port_id, value.into())
                .map_err(|error| error.to_string())?;
        }
        GraphAction::DeleteElements { node_ids, edge_ids } => {
            for id in edge_ids {
                graph.disconnect(id);
            }
            for id in node_ids {
                if graph
                    .get_node(id)
                    .is_some_and(|node| !RoutinePortNode::is_boundary(node.node_type()))
                {
                    graph.remove_node(id);
                }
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
        GraphAction::AddWirePoint {
            edge_id,
            index,
            position,
        } => graph
            .insert_wire_point(edge_id, index, position)
            .map_err(|error| error.to_string())?,
        GraphAction::MoveWirePoint { point_id, position } => graph
            .move_wire_point(point_id, position)
            .map_err(|error| error.to_string())?,
        GraphAction::RemoveWirePoint { point_id } => graph.remove_wire_point(point_id),
        GraphAction::BranchWire {
            edge_id,
            point_id,
            target,
            target_handle,
        } => {
            graph
                .branch_wire(edge_id, point_id, target, &target_handle)
                .map_err(|error| error.to_string())?;
        }
        GraphAction::Disconnect { edge_id } => {
            graph.disconnect(edge_id);
        }
    }
    Ok(())
}

fn add_new_node(
    graph: &mut Graph,
    node: Node,
    connection: Option<&NewNodeConnection>,
) -> Result<(), String> {
    let new_node_id = node.id();
    graph.add_node(node).map_err(|error| error.to_string())?;
    let Some(connection) = connection else {
        return Ok(());
    };
    let existing = graph
        .get_node(connection.node_id)
        .ok_or_else(|| format!("Node {} does not exist", connection.node_id))?;
    let pin = existing
        .get_port(&connection.port_id)
        .ok_or_else(|| format!("Port {} does not exist", connection.port_id))?;
    let (source, source_port, target, target_port) = match pin.direction() {
        PortDirection::Output => (
            connection.node_id,
            &connection.port_id,
            new_node_id,
            &connection.new_port_id,
        ),
        PortDirection::Input => (
            new_node_id,
            &connection.new_port_id,
            connection.node_id,
            &connection.port_id,
        ),
    };
    graph
        .connect_or_replace(source, source_port, target, target_port)
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn validate_routine_placement(
    graph: &Graph,
    type_id: &str,
    signatures: &[RoutineSignature],
) -> Result<(), String> {
    let Some((role, id)) = RoutinePortNode::parse(type_id) else {
        return Ok(());
    };
    match role {
        RoutinePortNode::On if graph.routine_for_event_entry(type_id).is_none() => {
            Err("Place event handlers on Main Graph".to_owned())
        }
        RoutinePortNode::Emit
            if id != graph.id()
                || !signatures
                    .iter()
                    .any(|signature| signature.id == id && signature.processes_event()) =>
        {
            Err("Place Emit in the event's processing graph".to_owned())
        }
        RoutinePortNode::Inputs | RoutinePortNode::Return => {
            Err("This boundary node is created with its graph".to_owned())
        }
        _ => Ok(()),
    }
}
