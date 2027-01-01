use crate::analysis::{Inputs, Output};
use pulse_codegen::{
    expression::{Expression, Reference},
    model::{LoweredNode, Statement},
    module::Effects,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

pub(crate) fn prune(models: &mut BTreeMap<Uuid, LoweredNode>, inputs: &Inputs, order: &[Uuid]) {
    let mut effectful = HashSet::new();
    for id in order {
        match &models[id] {
            LoweredNode::Expression { output, expression }
                if has_effects(expression, *id, inputs, &effectful) =>
            {
                effectful.insert((*id, output.clone()));
            }
            LoweredNode::RoutineCall {
                arguments, fields, ..
            } if arguments
                .iter()
                .any(|argument| has_effects(argument, *id, inputs, &effectful)) =>
            {
                effectful.extend(fields.iter().map(|(port, _)| (*id, port.clone())));
            }
            _ => {}
        }
    }

    let mut used = HashSet::new();
    let mut pending = Vec::new();
    let mut discarded = HashMap::new();
    for (id, model) in models.iter() {
        match model {
            LoweredNode::Statement { body, setup, .. } => {
                for statement in setup {
                    mark(statement.expression(), *id, inputs, &mut used, &mut pending);
                }
                for statement in body {
                    match statement {
                        Statement::Capture { output, expression } => {
                            if let Some(expression) = discard(expression, *id, inputs, &effectful) {
                                mark(&expression, *id, inputs, &mut used, &mut pending);
                                discarded.insert((*id, output.clone()), expression);
                            }
                        }
                        _ => mark(statement.expression(), *id, inputs, &mut used, &mut pending),
                    }
                }
            }
            LoweredNode::Emit { call } => {
                mark(call, *id, inputs, &mut used, &mut pending);
            }
            LoweredNode::Return { values } => {
                for value in values {
                    mark(value, *id, inputs, &mut used, &mut pending);
                }
            }
            LoweredNode::Branch { condition, .. } => {
                mark(condition, *id, inputs, &mut used, &mut pending)
            }
            _ => {}
        }
    }
    while let Some((id, port)) = pending.pop() {
        match &models[&id] {
            LoweredNode::Expression { output, expression } if *output == port => {
                mark(expression, id, inputs, &mut used, &mut pending);
            }
            LoweredNode::RoutineCall { arguments, .. } => {
                for argument in arguments {
                    mark(argument, id, inputs, &mut used, &mut pending);
                }
            }
            LoweredNode::Statement { body, .. } => {
                if let Some(expression) = body.iter().find_map(|statement| match statement {
                    Statement::Capture { output, expression } if *output == port => {
                        Some(expression)
                    }
                    _ => None,
                }) {
                    mark(expression, id, inputs, &mut used, &mut pending);
                }
            }
            _ => {}
        }
    }
    models.retain(|id, model| match model {
        LoweredNode::Expression { output, .. } => used.contains(&(*id, output.clone())),
        LoweredNode::RoutineCall { fields, .. } => fields
            .iter()
            .any(|(port, _)| used.contains(&(*id, port.clone()))),
        LoweredNode::Statement { body, .. } => {
            *body = std::mem::take(body)
                .into_iter()
                .filter_map(|statement| {
                    if let Statement::Capture { output, .. } = &statement
                        && !used.contains(&(*id, output.clone()))
                    {
                        return discarded
                            .remove(&(*id, output.clone()))
                            .map(Statement::Evaluate);
                    }
                    Some(statement)
                })
                .collect();
            true
        }
        _ => true,
    });
}

fn mark(
    expression: &Expression,
    id: Uuid,
    inputs: &Inputs,
    used: &mut HashSet<Output>,
    pending: &mut Vec<Output>,
) {
    for (reference, _) in expression.references() {
        let output = match reference {
            Reference::Input(port) => inputs.get(&(id, port.clone())).cloned(),
            Reference::Output(port) => Some((id, port.clone())),
            _ => None,
        };
        if let Some(output) = output
            && used.insert(output.clone())
        {
            pending.push(output);
        }
    }
}

fn has_effects(
    expression: &Expression,
    id: Uuid,
    inputs: &Inputs,
    effectful: &HashSet<Output>,
) -> bool {
    match expression {
        Expression::Reference {
            reference: Reference::Input(port),
            ..
        } => inputs
            .get(&(id, port.clone()))
            .is_some_and(|output| effectful.contains(output)),
        Expression::Call {
            function,
            arguments,
        } => {
            function.effects != Effects::Pure
                || arguments
                    .iter()
                    .any(|argument| has_effects(argument, id, inputs, effectful))
        }
        Expression::Int64Array(arguments) | Expression::Operation { arguments, .. } => arguments
            .iter()
            .any(|argument| has_effects(argument, id, inputs, effectful)),
        _ => false,
    }
}

fn discard(
    expression: &Expression,
    id: Uuid,
    inputs: &Inputs,
    effectful: &HashSet<Output>,
) -> Option<Expression> {
    if !has_effects(expression, id, inputs, effectful) {
        return None;
    }
    if let Expression::Operation { arguments, .. } = expression {
        let mut effects = arguments
            .iter()
            .filter(|argument| has_effects(argument, id, inputs, effectful));
        if let Some(argument) = effects.next()
            && effects.next().is_none()
        {
            return discard(argument, id, inputs, effectful);
        }
    }
    Some(expression.clone())
}
