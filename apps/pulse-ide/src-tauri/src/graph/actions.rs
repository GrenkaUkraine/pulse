use super::pin_groups::edit_group_pin;
use pulse_core::{
    graph::Graph,
    node::NodePosition,
    project::PinMode,
    value::Value,
    variable::{Variable, VariableOperation, VariableType},
};
use pulse_nodes::catalog;
use serde::Deserialize;
use uuid::Uuid;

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

impl GraphAction {
    pub(super) fn affects_diagnostics(&self) -> bool {
        !matches!(
            self,
            Self::MoveNodes { .. }
                | Self::SetLabel { .. }
                | Self::SetPinName { .. }
                | Self::SetProjectName { .. }
        )
    }
}

pub(super) fn apply_edit(graph: &mut Graph, action: GraphAction) -> Result<(), String> {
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

fn validate_position(position: &NodePosition) -> Result<(), String> {
    if position.x.is_finite() && position.y.is_finite() {
        Ok(())
    } else {
        Err("Node coordinates must be finite numbers".to_owned())
    }
}
