use pulse_codegen::model::LoweredNode;
use pulse_core::connection::Connection;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use uuid::Uuid;

pub(crate) struct ControlFlow {
    pub root: Uuid,
    pub nodes: Vec<Uuid>,
    pub before: HashMap<Uuid, HashSet<Uuid>>,
    pub completed: HashSet<Uuid>,
}

impl ControlFlow {
    pub fn contains(&self, id: &Uuid) -> bool {
        self.before.contains_key(id)
    }

    pub fn new(
        root: Uuid,
        edges: &HashMap<Uuid, Vec<&Connection>>,
        models: &BTreeMap<Uuid, LoweredNode>,
    ) -> Option<Self> {
        let mut reachable = HashSet::new();
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            if let Some(edges) = edges.get(&id) {
                pending.extend(edges.iter().map(|edge| edge.to_node()));
            }
        }
        let mut parents = HashMap::<Uuid, Vec<Uuid>>::new();
        let mut exits = Vec::new();
        for id in &reachable {
            let outgoing = edges.get(id).map_or(&[][..], Vec::as_slice);
            for edge in outgoing {
                parents.entry(edge.to_node()).or_default().push(*id);
            }
            let outputs = models.get(id)?.execution_outputs();
            let exits_here = outputs.is_empty()
                || outputs
                    .iter()
                    .any(|port| !outgoing.iter().any(|edge| edge.from_port() == *port));
            if exits_here {
                exits.push(*id);
            }
        }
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
                for edge in edges {
                    let next = edge.to_node();
                    let count = remaining.get_mut(&next)?;
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(next);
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
            root,
            nodes,
            before,
            completed,
        })
    }
}
