use super::pins::validate_pins;
use crate::error::Error;
use pulse_core::{
    board::BoardDefinition,
    graph::Graph,
    node::Node,
    port::{PortDirection, PortKind},
};
use pulse_nodes::catalog;
use std::collections::HashSet;
use uuid::Uuid;

pub(super) fn validate_node(
    graph: &Graph,
    node: &Node,
    board: &BoardDefinition,
    connected_inputs: &HashSet<(Uuid, &str)>,
) -> Vec<Error> {
    let Some(definition) = catalog::find(node.node_type()) else {
        return vec![Error::UnknownNodeType {
            node_id: node.id(),
            node_type: node.node_type().to_owned(),
        }];
    };
    let definition = match definition.resolve(node.pin_groups()) {
        Ok(definition) => definition,
        Err(message) => {
            return vec![Error::InvalidCodegen {
                node_id: node.id(),
                message,
            }];
        }
    };
    if !node.enabled() {
        return vec![Error::DisabledNode(node.id())];
    }
    if definition
        .requirements
        .as_ref()
        .is_some_and(|requirements| !requirements.matches(board))
    {
        return vec![Error::UnsupportedNode {
            node_id: node.id(),
            board_id: board.id.clone(),
        }];
    }
    let mut errors = Vec::new();
    for port in &definition.ports {
        let compatible = node.get_port(&port.id).is_some_and(|actual| {
            actual.kind() == &port.kind
                && actual.direction() == &port.direction
                && actual.data_type() == port.data_type.as_ref()
                && actual.max_connections() == port.max_connections
        });
        if !compatible {
            errors.push(Error::InvalidPort {
                node_id: node.id(),
                port_id: port.id.clone(),
            });
            continue;
        }
        if port.kind == PortKind::Data
            && !node.values().contains_key(&port.id)
            && ((port.direction == PortDirection::Input
                && !connected_inputs.contains(&(node.id(), port.id.as_str())))
                || (port.direction == PortDirection::Output && port.default_value.is_some()))
        {
            errors.push(Error::MissingValue {
                node_id: node.id(),
                port_id: port.id.clone(),
            });
        }
    }
    errors.extend(validate_pins(graph, node, board, &definition));
    let mut ports: Vec<_> = node.ports().collect();
    ports.sort_by_key(|port| port.id());
    for port in ports {
        if !definition
            .ports
            .iter()
            .any(|expected| expected.id == port.id())
        {
            errors.push(Error::InvalidPort {
                node_id: node.id(),
                port_id: port.id().to_owned(),
            });
        }
    }
    errors
}
