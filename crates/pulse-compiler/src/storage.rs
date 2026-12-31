use crate::{
    analysis::{Inputs, Output},
    control_flow::ControlFlow,
};
use pulse_codegen::{expression::Reference, model::LoweredNode};
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

pub(crate) fn persistent_outputs<'a>(
    flows: impl IntoIterator<Item = &'a ControlFlow>,
    models: &BTreeMap<Uuid, LoweredNode>,
    inputs: &Inputs,
) -> HashSet<Output> {
    let mut persistent = HashSet::new();
    for flow in flows {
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
                        LoweredNode::RoutineCall { arguments, .. } => {
                            pending.extend(arguments.iter().map(|argument| (producer, argument)));
                        }
                        LoweredNode::Statement { .. }
                            if producer != *consumer
                                && !flow.before[consumer].contains(&producer) =>
                        {
                            persistent.insert((producer, port));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    persistent
}
