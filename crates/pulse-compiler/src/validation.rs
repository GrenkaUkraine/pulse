use crate::error::Error;
use pulse_core::{
    board::BoardDefinition,
    connection::Connection,
    graph::Graph,
    node::Node,
    port::{DataType, PortDirection, PortKind},
    project::PinMode,
    value::Value,
};
use pulse_nodes::{
    catalog,
    codegen::{Codegen, EntryTarget},
    definition::NodeDefinition,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub struct ValidationResult {
    pub setup: Option<Uuid>,
    pub loop_entry: Option<Uuid>,
    pub nodes: Vec<Uuid>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Visited,
}

pub fn validate(graph: &Graph) -> Result<ValidationResult, Error> {
    inspect(graph).map_err(|errors| errors.into_iter().next().expect("non-empty error report"))
}

pub fn inspect(graph: &Graph) -> Result<ValidationResult, Vec<Error>> {
    let board = graph
        .project()
        .board()
        .ok_or_else(|| vec![Error::UnknownBoard(graph.project().board_id().to_owned())])?;
    let mut nodes: Vec<_> = graph.nodes().collect();
    nodes.sort_by_key(|node| node.id());
    let mut errors = Vec::new();
    let mut roots = Vec::new();
    let mut entry = |target| match find_entry(&nodes, target) {
        Ok(id) => {
            roots.extend(id);
            id
        }
        Err(error) => {
            if let Error::DuplicateEntryPoint { node_ids, .. } = &error {
                roots.extend(node_ids);
            }
            errors.push(error);
            None
        }
    };
    let setup = entry(EntryTarget::Setup);
    let loop_entry = entry(EntryTarget::Loop);
    let mut execution = HashMap::<Uuid, Vec<&Connection>>::new();
    let mut data = HashMap::<Uuid, Vec<&Connection>>::new();
    let mut parents = HashMap::new();
    let mut connected_inputs = HashSet::new();
    for connection in graph.connections() {
        let source = graph.get_node(connection.from_node()).unwrap();
        let port = source.get_port(connection.from_port()).unwrap();
        match port.kind() {
            PortKind::Execution => {
                execution.entry(source.id()).or_default().push(connection);
                parents.insert(connection.to_node(), source.id());
            }
            PortKind::Data => {
                data.entry(connection.to_node())
                    .or_default()
                    .push(connection);
                connected_inputs.insert((connection.to_node(), connection.to_port()));
            }
        }
    }
    let (execution_nodes, execution_errors) = visit_nodes(roots, &execution, PortKind::Execution);
    errors.extend(execution_errors);
    let mut execution_ids: Vec<_> = execution_nodes.into_iter().collect();
    execution_ids.sort();
    let (reachable, data_errors) =
        visit_nodes(execution_ids.iter().copied(), &data, PortKind::Data);
    errors.extend(data_errors);
    let mut reachable_ids: Vec<_> = reachable.into_iter().collect();
    reachable_ids.sort();
    for id in &reachable_ids {
        let node = graph.get_node(*id).unwrap();
        errors.extend(validate_node(graph, node, board, &connected_inputs));
    }
    let completed_setup = setup_nodes(graph, setup, &execution);
    for id in execution_ids {
        errors.extend(validate_data_order(
            graph,
            id,
            &parents,
            &data,
            loop_entry,
            &completed_setup,
        ));
    }
    let mut unique = Vec::new();
    for error in errors {
        if !unique.contains(&error) {
            unique.push(error);
        }
    }
    if !unique.is_empty() {
        return Err(unique);
    }
    Ok(ValidationResult {
        setup,
        loop_entry,
        nodes: reachable_ids,
    })
}

fn find_entry(nodes: &[&Node], target: EntryTarget) -> Result<Option<Uuid>, Error> {
    let ids: Vec<_> = nodes
        .iter()
        .filter(|node| {
            let Some(definition) = catalog::find(node.node_type()) else {
                return false;
            };
            matches!(
                definition.codegen,
                Codegen::Entry { target: entry_target, .. } if entry_target == target
            )
        })
        .map(|node| node.id())
        .collect();
    if ids.len() > 1 {
        return Err(Error::DuplicateEntryPoint {
            node_type: match target {
                EntryTarget::Setup => "setup",
                EntryTarget::Loop => "loop",
            }
            .to_owned(),
            node_ids: ids,
        });
    }
    Ok(ids.first().copied())
}

fn visit_nodes(
    roots: impl IntoIterator<Item = Uuid>,
    connections: &HashMap<Uuid, Vec<&Connection>>,
    kind: PortKind,
) -> (HashSet<Uuid>, Vec<Error>) {
    let mut errors = Vec::new();
    let mut states = HashMap::new();
    for root in roots {
        let mut stack = vec![(root, None, false)];
        while let Some((node_id, port_id, finished)) = stack.pop() {
            if finished {
                states.insert(node_id, VisitState::Visited);
                continue;
            }
            match states.get(&node_id) {
                Some(VisitState::Visited) => continue,
                Some(VisitState::Visiting) => {
                    errors.push(Error::Cycle {
                        node_id,
                        port_id: port_id.map(str::to_owned),
                        kind: kind.clone(),
                    });
                    continue;
                }
                None => {}
            }
            states.insert(node_id, VisitState::Visiting);
            stack.push((node_id, port_id, true));
            if let Some(edges) = connections.get(&node_id) {
                for edge in edges.iter().rev() {
                    let (next, port_id) = match kind {
                        PortKind::Execution => (edge.to_node(), edge.to_port()),
                        PortKind::Data => (edge.from_node(), edge.from_port()),
                    };
                    stack.push((next, Some(port_id), false));
                }
            }
        }
    }
    (states.into_keys().collect(), errors)
}

fn validate_node(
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

fn setup_nodes(
    graph: &Graph,
    setup: Option<Uuid>,
    execution: &HashMap<Uuid, Vec<&Connection>>,
) -> HashSet<Uuid> {
    let mut nodes = HashSet::new();
    let mut current = setup;
    while let Some(id) = current {
        if !nodes.insert(id) {
            break;
        }
        let node = graph.get_node(id).unwrap();
        let outputs = node.ports().filter(|port| {
            port.kind() == &PortKind::Execution && port.direction() == &PortDirection::Output
        });
        if outputs.count() != 1 {
            break;
        }
        current = execution
            .get(&id)
            .and_then(|edges| edges.first())
            .map(|edge| edge.to_node());
    }
    nodes
}

fn validate_data_order(
    graph: &Graph,
    node_id: Uuid,
    parents: &HashMap<Uuid, Uuid>,
    data: &HashMap<Uuid, Vec<&Connection>>,
    loop_entry: Option<Uuid>,
    completed_setup: &HashSet<Uuid>,
) -> Vec<Error> {
    let mut errors = Vec::new();
    let mut ancestors = HashSet::new();
    let mut current = node_id;
    while let Some(parent) = parents.get(&current) {
        if !ancestors.insert(*parent) {
            break;
        }
        current = *parent;
    }
    if loop_entry.is_some_and(|entry| node_id == entry || ancestors.contains(&entry)) {
        ancestors.extend(completed_setup);
    }
    let mut visited = HashSet::new();
    let mut stack = vec![node_id];
    while let Some(consumer) = stack.pop() {
        if !visited.insert(consumer) {
            continue;
        }
        if let Some(edges) = data.get(&consumer) {
            for edge in edges.iter().rev() {
                let source = graph.get_node(edge.from_node()).unwrap();
                let requires_execution = source.ports().any(|port| {
                    port.kind() == &PortKind::Execution && port.direction() == &PortDirection::Input
                });
                if requires_execution {
                    if !ancestors.contains(&source.id()) {
                        errors.push(Error::ValueBeforeExecution {
                            node_id: consumer,
                            port_id: edge.to_port().to_owned(),
                            source_node: source.id(),
                        });
                    }
                } else {
                    stack.push(source.id());
                }
            }
        }
    }
    errors
}

fn validate_pins(
    graph: &Graph,
    node: &Node,
    board: &BoardDefinition,
    definition: &NodeDefinition,
) -> Vec<Error> {
    let mut errors = Vec::new();
    for port in &definition.ports {
        if port.data_type != Some(DataType::Pin) || port.direction != PortDirection::Input {
            continue;
        }
        let connection = graph
            .connections()
            .find(|edge| edge.to_node() == node.id() && edge.to_port() == port.id);
        let value = if let Some(edge) = connection {
            let source = graph.get_node(edge.from_node()).unwrap();
            let source_definition = catalog::find(source.node_type());
            let constant = source_definition
                .as_ref()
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
