use super::{execution::chain, project::local_declarations};
use crate::{
    Registry, analysis::Analysis, context::Context, diagnostics::Diagnostic, error::Error,
    validation,
};
use pulse_codegen::model::EntryTarget;
use pulse_core::graph::{Graph, Routine, RoutinePortNode};
use pulse_nodes::routines::{cpp_type, result_fields, result_type, symbol};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct Routines {
    pub function_header: String,
    pub function_source: String,
    pub event_prototypes: String,
    pub event_source: String,
    pub event_declarations: Vec<String>,
    pub event_setup: Vec<String>,
    pub modules: BTreeSet<String>,
}

pub(crate) fn render(project: &Graph, registry: &Registry) -> Result<Routines, Vec<Diagnostic>> {
    let mut output = Routines::default();
    let mut function_declarations = BTreeSet::new();
    let mut errors = Vec::new();
    let mut calls = BTreeMap::<Uuid, Vec<(Uuid, Uuid)>>::new();
    for routine in project.routines() {
        let signature = &routine.signature;
        if !signature.is_callable() {
            continue;
        }
        let report = |error| Diagnostic {
            graph_id: routine.graph.id(),
            error,
        };
        let (analysis, inputs, result) = match analyze(routine, project, registry) {
            Ok(analyzed) => analyzed,
            Err(invalid) => {
                errors.extend(invalid.into_iter().map(report));
                continue;
            }
        };
        calls.insert(
            signature.id,
            analysis
                .definitions
                .iter()
                .filter_map(|(&id, definition)| {
                    let (role, target) = RoutinePortNode::parse(&definition.id)?;
                    (role == RoutinePortNode::Call).then_some((target, id))
                })
                .collect(),
        );
        let mut context = match Context::new(analysis) {
            Ok(context) => context,
            Err(error) => {
                errors.push(report(error));
                continue;
            }
        };
        let mut arguments = Vec::new();
        for (index, parameter) in signature.parameters.iter().enumerate() {
            let name = format!("arg_{index}");
            arguments.push(format!("{} {name}", cpp_type(parameter.data_type).cpp()));
            context.set_parameter(inputs, parameter.id.to_string(), name);
        }
        let event = signature.is_event();
        let result_name = if signature.outputs.is_empty() {
            "void".to_owned()
        } else {
            result_type(signature)
        };
        let prototype = format!(
            "{result_name} {}({})",
            symbol(signature),
            arguments.join(", ")
        );
        if event || signature.execution {
            context.variable_names = crate::symbols::variable_names(project.variables());
        }
        if let Err(error) = context.prepare() {
            errors.push(report(error));
            continue;
        }
        let body = if let Some(result) = result {
            context.return_values(result, &signature.outputs)
        } else {
            chain(&context, context.setup_flow.as_ref()).map(|flow| {
                let mut body = String::new();
                local_declarations(&mut body, &context.setup_declarations);
                body.push_str(&flow);
                body
            })
        };
        let body = match body {
            Ok(body) => body,
            Err(error) => {
                errors.push(report(error));
                continue;
            }
        };
        if event {
            output
                .event_prototypes
                .push_str(&format!("static {prototype};\n"));
            output
                .event_source
                .push_str(&format!("static {prototype} {{\n{body}}}\n\n"));
            output.event_declarations.extend(context.declarations);
            output.event_setup.extend(context.setup);
        } else {
            if !signature.outputs.is_empty() {
                output
                    .function_header
                    .push_str(&format!("struct {result_name} {{\n"));
                for (pin, field) in signature.outputs.iter().zip(result_fields(signature)) {
                    output
                        .function_header
                        .push_str(&format!("    {} {field};\n", cpp_type(pin.data_type).cpp()));
                }
                output.function_header.push_str("};\n\n");
            }
            output
                .function_header
                .push_str(&format!("{prototype};\n\n"));
            let definition = format!("{prototype} {{\n{body}}}\n\n");
            if signature.execution {
                output.event_source.push_str(&definition);
                output.event_declarations.extend(context.declarations);
                output.event_setup.extend(context.setup);
            } else {
                output.function_source.push_str(&definition);
                function_declarations.extend(context.declarations);
            }
        }
        output.modules.extend(context.used_modules);
    }
    if let Some((graph_id, node_id)) = find_cycle(&calls) {
        errors.push(Diagnostic {
            graph_id,
            error: Error::InvalidCodegen {
                node_id,
                message: "Functions and events cannot call each other in a cycle".to_owned(),
            },
        });
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    if !output.function_header.is_empty() {
        output.function_header.insert_str(
            0,
            r#"#pragma once
#include <Arduino.h>
#include <stdint.h>

template <typename Compute>
class PulseMemo {
    Compute compute;
    decltype(compute()) value{};
    bool ready = false;

public:
    explicit PulseMemo(Compute compute) : compute(compute) {}

    const decltype(value)& get() {
        if (!ready) {
            value = compute();
            ready = true;
        }
        return value;
    }
};

template <typename Compute>
PulseMemo<Compute> pulse_memoize(Compute compute) {
    return PulseMemo<Compute>(compute);
}

"#,
        );
        for declaration in function_declarations.into_iter().rev() {
            output
                .function_source
                .insert_str(0, &format!("{declaration}\n"));
        }
    }
    Ok(output)
}

fn analyze<'a>(
    routine: &'a Routine,
    project: &Graph,
    registry: &Registry,
) -> Result<(Analysis<'a>, Uuid, Option<Uuid>), Vec<Error>> {
    let signature = &routine.signature;
    let boundary = |role: RoutinePortNode| {
        let type_id = role.type_id(signature.id);
        let mut nodes = routine
            .graph
            .nodes()
            .filter(|node| node.node_type() == type_id);
        let node = nodes.next()?;
        nodes.next().is_none().then_some(node.id())
    };
    let invalid = |message| {
        vec![Error::InvalidCodegen {
            node_id: signature.id,
            message: format!("{} {message}", signature.name),
        }]
    };
    let inputs = boundary(RoutinePortNode::Inputs);
    if signature.is_event() {
        let inputs = inputs.ok_or_else(|| invalid("must have one On Event node"))?;
        let analysis = validation::analyze_event(routine, project, registry)?;
        if analysis.setup_flow.is_none() {
            return Err(invalid("has no enabled On Event node"));
        }
        return Ok((analysis, inputs, None));
    }
    let (Some(inputs), Some(result)) = (inputs, boundary(RoutinePortNode::Return)) else {
        return Err(invalid("must have one Inputs and one Return node"));
    };
    if signature.execution {
        let analysis = validation::analyze_execution(
            &routine.graph,
            project,
            registry,
            EntryTarget::Function,
            None,
        )?;
        if !signature.outputs.is_empty()
            && !analysis
                .setup_flow
                .as_ref()
                .is_some_and(|flow| flow.completed.contains(&result))
        {
            return Err(vec![Error::InvalidCodegen {
                node_id: result,
                message: "Every execution path in a function with outputs must reach Return"
                    .to_owned(),
            }]);
        }
        return Ok((analysis, inputs, None));
    }
    let analysis = validation::analyze_function(routine, project, registry, result)?;
    Ok((analysis, inputs, Some(result)))
}

fn find_cycle(calls: &BTreeMap<Uuid, Vec<(Uuid, Uuid)>>) -> Option<(Uuid, Uuid)> {
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    for &root in calls.keys() {
        let mut stack = vec![(root, None, false)];
        while let Some((id, caller, leaving)) = stack.pop() {
            if leaving {
                visiting.remove(&id);
                visited.insert(id);
            } else if !visited.contains(&id) {
                if !visiting.insert(id) {
                    return caller;
                }
                stack.push((id, caller, true));
                for &(target, node_id) in calls.get(&id).into_iter().flatten() {
                    stack.push((target, Some((id, node_id)), false));
                }
            }
        }
    }
    None
}
