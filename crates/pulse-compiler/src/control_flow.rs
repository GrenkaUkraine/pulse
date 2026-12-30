use pulse_core::{graph::Graph, port::PortKind};
use pulse_nodes::{catalog, codegen::Codegen};
use std::collections::{BTreeSet, HashMap, HashSet};
use uuid::Uuid;

pub(crate) struct ControlFlow {
    pub nodes: Vec<Uuid>,
    pub before: HashMap<Uuid, HashSet<Uuid>>,
    pub completed: HashSet<Uuid>,
    pub has_merges: bool,
}

impl ControlFlow {
    pub fn new(graph: &Graph, root: Uuid) -> Option<Self> {
        let mut edges = HashMap::<Uuid, Vec<(String, Uuid)>>::new();
        for edge in graph.connections() {
            if graph
                .get_node(edge.from_node())?
                .get_port(edge.from_port())?
                .kind()
                == &PortKind::Execution
            {
                edges
                    .entry(edge.from_node())
                    .or_default()
                    .push((edge.from_port().to_owned(), edge.to_node()));
            }
        }
        let mut reachable = HashSet::new();
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            if let Some(edges) = edges.get(&id) {
                pending.extend(edges.iter().map(|(_, next)| *next));
            }
        }
        let mut parents = HashMap::<Uuid, Vec<Uuid>>::new();
        let mut exits = Vec::new();
        for id in &reachable {
            let outgoing = edges.get(id).map_or(&[][..], Vec::as_slice);
            for (_, next) in outgoing {
                parents.entry(*next).or_default().push(*id);
            }
            let connected = |port: &str| outgoing.iter().any(|(name, _)| name == port);
            let definition = catalog::find(graph.get_node(*id)?.node_type());
            let exits_here = match definition.as_ref().map(|definition| &definition.codegen) {
                Some(Codegen::Entry { next, .. } | Codegen::Statement { next, .. }) => {
                    !connected(next)
                }
                Some(codegen @ Codegen::Registered(_)) => codegen
                    .registered_next()
                    .is_none_or(|next| !connected(&next)),
                Some(Codegen::Branch { branches, .. }) => {
                    !connected(&branches.when_true) || !connected(&branches.when_false)
                }
                _ => true,
            };
            if exits_here {
                exits.push(*id);
            }
        }
        let has_merges = parents.values().any(|parents| parents.len() > 1);
        let mut remaining: HashMap<_, _> = reachable
            .iter()
            .map(|id| (*id, parents.get(id).map_or(0, Vec::len)))
            .collect();
        let mut ready: BTreeSet<_> = remaining
            .iter()
            .filter_map(|(id, count)| (*count == 0).then_some(*id))
            .collect();
        let mut before = HashMap::new();
        let mut after = HashMap::<Uuid, HashSet<Uuid>>::new();
        let mut nodes = Vec::new();
        while let Some(id) = ready.pop_first() {
            let predecessors = parents.get(&id).map_or(&[][..], Vec::as_slice);
            let mut guaranteed = predecessors
                .first()
                .map_or_else(HashSet::new, |parent| after[parent].clone());
            for parent in predecessors.iter().skip(1) {
                guaranteed.retain(|source| after[parent].contains(source));
            }
            before.insert(id, guaranteed.clone());
            guaranteed.insert(id);
            after.insert(id, guaranteed);
            nodes.push(id);
            if let Some(edges) = edges.get(&id) {
                for (_, next) in edges {
                    let count = remaining.get_mut(next)?;
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(*next);
                    }
                }
            }
        }
        if nodes.len() != reachable.len() {
            return None;
        }
        let mut completed = exits
            .first()
            .map_or_else(HashSet::new, |id| after[id].clone());
        for id in exits.iter().skip(1) {
            completed.retain(|source| after[id].contains(source));
        }
        Some(Self {
            nodes,
            before,
            completed,
            has_merges,
        })
    }
}
