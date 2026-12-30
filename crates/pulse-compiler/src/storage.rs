use crate::control_flow::ControlFlow;
use pulse_codegen::{
    expression::Reference,
    model::{EntryTarget, LoweredNode},
};
use pulse_core::graph::Graph;
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

type Output = (Uuid, String);
type Inputs = HashMap<Output, Output>;

#[derive(Default)]
pub(crate) struct Storage {
    pub persistent: HashSet<Output>,
    pub setup: HashSet<Uuid>,
    pub loop_body: HashSet<Uuid>,
}
impl Storage {
    pub fn new(graph: &Graph, models: &BTreeMap<Uuid, LoweredNode>, inputs: &Inputs) -> Self {
        let mut result = Self::default();
        for target in [EntryTarget::Setup, EntryTarget::Loop] {
            let root = models.iter().find_map(|(id, model)| match model {
                LoweredNode::Entry { target: entry, .. } if *entry == target => Some(*id),
                _ => None,
            });
            let Some(root) = root else {
                continue;
            };
            let flow = ControlFlow::new(graph, root).expect("validated execution flow");
            for consumer in &flow.nodes {
                let mut pending = models[consumer]
                    .expressions()
                    .into_iter()
                    .map(|expression| (*consumer, expression))
                    .collect::<Vec<_>>();
                let mut visited = HashSet::new();
                while let Some((id, expression)) = pending.pop() {
                    for (reference, _) in expression.references() {
                        let source = match reference {
                            Reference::Input(port) => inputs.get(&(id, port.clone())).cloned(),
                            Reference::Output(port) => Some((id, port.clone())),
                            _ => None,
                        };
                        let Some((producer, port)) = source else {
                            continue;
                        };
                        if !visited.insert((producer, port.clone())) {
                            continue;
                        }
                        match &models[&producer] {
                            LoweredNode::Expression { expression, .. } => {
                                pending.push((producer, expression))
                            }
                            LoweredNode::Statement { .. } => {
                                if producer != *consumer
                                    && !flow.before[consumer].contains(&producer)
                                {
                                    result.persistent.insert((producer, port));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            match target {
                EntryTarget::Setup => result.setup.extend(flow.nodes),
                EntryTarget::Loop => result.loop_body.extend(flow.nodes),
            }
        }
        result
    }
}
