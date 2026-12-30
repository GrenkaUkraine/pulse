use crate::{
    analysis::{Connections, NodeModels},
    error::Error,
};
use pulse_core::{
    board::BoardDefinition,
    graph::Graph,
    node::Node,
    port::{DataType, PortDirection},
    project::PinMode,
    value::Value,
};
use pulse_nodes::definition::NodeDefinition;

pub(super) fn validate_pins(
    graph: &Graph,
    node: &Node,
    board: &BoardDefinition,
    definition: &NodeDefinition,
    connections: &Connections<'_>,
    models: &NodeModels<'_>,
) -> Vec<Error> {
    let mut errors = Vec::new();
    for port in &definition.ports {
        if port.data_type != Some(DataType::Pin) || port.direction != PortDirection::Input {
            continue;
        }
        let connection = connections.inputs.get(&(node.id(), port.id.as_str()));
        let value = if let Some(edge) = connection {
            let source = graph.get_node(edge.from_node()).unwrap();
            let constant = models
                .definition(source.node_type())
                .and_then(|definition| {
                    definition
                        .ports
                        .iter()
                        .find(|output| output.id == edge.from_port())
                })
                .is_some_and(|output| output.default_value.is_some());
            if constant {
                source.values().get(edge.from_port())
            } else {
                None
            }
        } else {
            node.values().get(&port.id)
        };
        let Some(Value::Pin(pin_id)) = value else {
            if value.is_some() || connection.is_some() {
                errors.push(Error::UnresolvedPin {
                    node_id: node.id(),
                    port_id: port.id.to_owned(),
                });
            }
            continue;
        };
        let mode = graph.project().pin_mode(pin_id);
        let compatible = board.pin(pin_id).zip(mode).is_some_and(|(pin, mode)| {
            mode != PinMode::Unused
                && pin.supports_mode(mode)
                && port
                    .pin_requirements
                    .as_ref()
                    .is_none_or(|requirements| requirements.matches(pin, mode))
        });
        if !compatible {
            errors.push(Error::InvalidPin {
                node_id: node.id(),
                port_id: port.id.to_owned(),
                pin: pin_id.clone(),
            });
        }
    }
    errors
}
