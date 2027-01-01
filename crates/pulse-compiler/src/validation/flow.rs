use crate::error::Error;
use pulse_codegen::model::{EntryTarget, LoweredNode};
use pulse_core::{
    connection::Connection,
    graph::Graph,
    port::{PortDirection, PortKind},
};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Visited,
}

pub(super) fn find_entry(
    models: &BTreeMap<Uuid, LoweredNode>,
    target: EntryTarget,
) -> Result<Option<Uuid>, Error> {
    let ids: Vec<_> = models
        .iter()
        .filter_map(|(id, model)| match model {
            LoweredNode::Entry { target: entry, .. } if *entry == target => Some(*id),
            _ => None,
        })
        .collect();
    if ids.len() > 1 {
        return Err(Error::DuplicateEntryPoint {
            node_type: match target {
                EntryTarget::Setup => "setup",
                EntryTarget::Loop => "loop",
                EntryTarget::Event => "event",
                EntryTarget::Function => "function",
            }
            .to_owned(),
            node_ids: ids,
        });
    }
    Ok(ids.first().copied())
}

pub(super) fn visit_nodes(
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

pub(super) fn validate_data_order(
    graph: &Graph,
    node_id: Uuid,
    available: &HashSet<Uuid>,
    data: &HashMap<Uuid, Vec<&Connection>>,
) -> Vec<Error> {
    let mut errors = Vec::new();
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
                }) || (graph
                    .routine_for_event_entry(source.node_type())
                    .is_some());
                if requires_execution {
                    if !available.contains(&source.id()) {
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
