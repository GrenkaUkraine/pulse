use crate::error::Error;
use pulse_core::{
    connection::Connection,
    graph::Graph,
    node::Node,
    port::{PortDirection, PortKind},
};
use pulse_nodes::catalog;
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
    let mut nodes: Vec<_> = graph.nodes().collect();
    nodes.sort_by_key(|node| node.id());
    let setup = find_entry(&nodes, "flow.setup")?;
    let loop_entry = find_entry(&nodes, "flow.loop")?;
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
    let execution_nodes = visit_nodes(
        setup.into_iter().chain(loop_entry),
        &execution,
        PortKind::Execution,
    )?;
    let mut execution_ids: Vec<_> = execution_nodes.into_iter().collect();
    execution_ids.sort();
    let reachable = visit_nodes(execution_ids.iter().copied(), &data, PortKind::Data)?;
    let mut reachable_ids: Vec<_> = reachable.into_iter().collect();
    reachable_ids.sort();
    for id in &reachable_ids {
        let node = graph.get_node(*id).unwrap();
        validate_node(node, &connected_inputs)?;
    }
    let completed_setup = setup_nodes(graph, setup, &execution);
    for id in execution_ids {
        validate_data_order(graph, id, &parents, &data, loop_entry, &completed_setup)?;
    }
    Ok(ValidationResult {
        setup,
        loop_entry,
        nodes: reachable_ids,
    })
}

fn find_entry(nodes: &[&Node], node_type: &str) -> Result<Option<Uuid>, Error> {
    let ids: Vec<_> = nodes
        .iter()
        .filter(|node| node.node_type() == node_type)
        .map(|node| node.id())
        .collect();
    if ids.len() > 1 {
        return Err(Error::DuplicateEntryPoint {
            node_type: node_type.to_owned(),
            node_ids: ids,
        });
    }
    Ok(ids.first().copied())
}

fn visit_nodes(
    roots: impl IntoIterator<Item = Uuid>,
    connections: &HashMap<Uuid, Vec<&Connection>>,
    kind: PortKind,
) -> Result<HashSet<Uuid>, Error> {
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
                    return Err(Error::Cycle {
                        node_id,
                        port_id: port_id.map(str::to_owned),
                        kind,
                    });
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
    Ok(states.into_keys().collect())
}

fn validate_node(node: &Node, connected_inputs: &HashSet<(Uuid, &str)>) -> Result<(), Error> {
    let definition = catalog::find(node.node_type()).ok_or_else(|| Error::UnknownNodeType {
        node_id: node.id(),
        node_type: node.node_type().to_owned(),
    })?;
    if !node.enabled() {
        return Err(Error::DisabledNode(node.id()));
    }
    for port in &definition.ports {
        let actual = node.get_port(port.id).ok_or_else(|| Error::InvalidPort {
            node_id: node.id(),
            port_id: port.id.to_owned(),
        })?;
        if actual.kind() != &port.kind
            || actual.direction() != &port.direction
            || actual.data_type() != port.data_type.as_ref()
            || actual.max_connections() != port.max_connections
        {
            return Err(Error::InvalidPort {
                node_id: node.id(),
                port_id: port.id.to_owned(),
            });
        }
        if port.kind == PortKind::Data
            && !node.values().contains_key(port.id)
            && ((port.direction == PortDirection::Input
                && !connected_inputs.contains(&(node.id(), port.id)))
                || (port.direction == PortDirection::Output && port.default_value.is_some()))
        {
            return Err(Error::MissingValue {
                node_id: node.id(),
                port_id: port.id.to_owned(),
            });
        }
    }
    let mut ports: Vec<_> = node.ports().collect();
    ports.sort_by_key(|port| port.id());
    for port in ports {
        if !definition
            .ports
            .iter()
            .any(|expected| expected.id == port.id())
        {
            return Err(Error::InvalidPort {
                node_id: node.id(),
                port_id: port.id().to_owned(),
            });
        }
    }
    Ok(())
}

fn setup_nodes(
    graph: &Graph,
    setup: Option<Uuid>,
    execution: &HashMap<Uuid, Vec<&Connection>>,
) -> HashSet<Uuid> {
    let mut nodes = HashSet::new();
    let mut current = setup;
    while let Some(id) = current {
        nodes.insert(id);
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
) -> Result<(), Error> {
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
                        return Err(Error::ValueBeforeExecution {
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
    Ok(())
}
