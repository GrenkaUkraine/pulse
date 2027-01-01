use super::{execution::chain, project::local_declarations};
use crate::{
    Registry, analysis::Analysis, context::Context, diagnostics::Diagnostic, error::Error,
    validation,
};
use pulse_codegen::model::EntryTarget;
use pulse_core::graph::{Graph, Routine, RoutineParameter, RoutinePortNode};
use pulse_nodes::routines::{RoutineSymbols, argument_names, cpp_type, result_fields};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct Routines {
    pub functions: RoutineFile,
    pub events: RoutineFile,
    pub setup_initializers: Vec<String>,
    pub modules: BTreeSet<String>,
}

#[derive(Default)]
pub(crate) struct RoutineFile {
    pub header: String,
    pub source: String,
    pub private_prototypes: String,
    pub declarations: BTreeSet<String>,
    pub variables: BTreeSet<Uuid>,
}

impl RoutineFile {
    fn collect_context(&mut self, context: &Context<'_>) {
        self.declarations
            .extend(context.declarations.iter().cloned());
        self.variables.extend(
            context
                .lowered
                .keys()
                .filter_map(|&id| context.graph.get_node(id)?.variable_id()),
        );
    }
}

struct CallSite {
    target: Uuid,
    graph_id: Uuid,
    node_id: Uuid,
}

fn call_sites(analysis: &Analysis<'_>) -> Vec<CallSite> {
    analysis
        .definitions
        .iter()
        .filter_map(|(&node_id, definition)| {
            let (role, target) = RoutinePortNode::parse(&definition.id)?;
            (role == RoutinePortNode::Call).then_some(CallSite {
                target,
                graph_id: analysis.graph.id(),
                node_id,
            })
        })
        .collect()
}

pub(crate) fn render(project: &Graph, registry: &Registry) -> Result<Routines, Vec<Diagnostic>> {
    let mut output = Routines::default();
    let symbols = RoutineSymbols::new(project);
    let mut errors = Vec::new();
    let mut calls = BTreeMap::<Uuid, Vec<CallSite>>::new();
    for routine in project.routines() {
        let signature = &routine.signature;
        if !signature.is_callable() {
            continue;
        }
        if signature.is_event() {
            match render_event(routine, project, registry, &symbols, &mut output) {
                Ok(sites) => {
                    calls.insert(signature.id, sites);
                }
                Err(invalid) => errors.extend(invalid),
            }
            continue;
        }
        let report = |error| Diagnostic {
            graph_id: routine.graph.id(),
            error,
        };
        let (analysis, inputs, result) = match analyze_function(routine, project, registry) {
            Ok(analyzed) => analyzed,
            Err(invalid) => {
                errors.extend(invalid.into_iter().map(report));
                continue;
            }
        };
        calls.insert(signature.id, call_sites(&analysis));
        let mut context = match Context::new(analysis) {
            Ok(context) => context,
            Err(error) => {
                errors.push(report(error));
                continue;
            }
        };
        let mut arguments = Vec::new();
        for (parameter, name) in signature
            .parameters
            .iter()
            .zip(argument_names(&signature.parameters))
        {
            arguments.push(format!("{} {name}", cpp_type(parameter.data_type).cpp()));
            context.set_parameter(inputs, parameter.id.to_string(), name);
        }
        let result_name = if signature.outputs.is_empty() {
            "void".to_owned()
        } else {
            symbols.result_type(signature)
        };
        let prototype = format!(
            "{result_name} {}({})",
            symbols.symbol(signature),
            arguments.join(", ")
        );
        if signature.execution {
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
        if !signature.outputs.is_empty() {
            output
                .functions
                .header
                .push_str(&format!("struct {result_name} {{\n"));
            for (pin, field) in signature.outputs.iter().zip(result_fields(signature)) {
                output
                    .functions
                    .header
                    .push_str(&format!("    {} {field};\n", cpp_type(pin.data_type).cpp()));
            }
            output.functions.header.push_str("};\n\n");
        }
        output
            .functions
            .header
            .push_str(&format!("{prototype};\n\n"));
        output
            .functions
            .source
            .push_str(&format!("{prototype} {{\n{body}}}\n\n"));
        output.functions.collect_context(&context);
        output.setup_initializers.extend(context.setup);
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
    if !output.functions.header.is_empty() {
        output.functions.header.insert_str(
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
    }
    if !output.events.header.is_empty() {
        output.events.header.insert_str(
            0,
            "#pragma once\n#include <Arduino.h>\n#include <stdint.h>\n\n",
        );
    }
    Ok(output)
}

fn render_event(
    routine: &Routine,
    project: &Graph,
    registry: &Registry,
    symbols: &RoutineSymbols,
    output: &mut Routines,
) -> Result<Vec<CallSite>, Vec<Diagnostic>> {
    use pulse_codegen::model::LoweredNode;
    let signature = &routine.signature;
    let on = RoutinePortNode::On.type_id(signature.id);
    let mut handlers = project.nodes().filter(|node| node.node_type() == on);
    let handler = handlers.next();
    if let Some(duplicate) = handlers.next() {
        return Err(vec![Diagnostic {
            graph_id: project.id(),
            error: Error::InvalidCodegen {
                node_id: duplicate.id(),
                message: format!("Only one On {} handler is allowed", signature.name),
            },
        }]);
    }
    let mut sites = Vec::new();
    let emits = if signature.processes_event() {
        let graph_id = routine.graph.id();
        let analysis = validation::analyze_execution(
            &routine.graph,
            project,
            registry,
            EntryTarget::Event,
            None,
            None,
        )
        .map_err(|errors| {
            errors
                .into_iter()
                .map(|error| Diagnostic { graph_id, error })
                .collect::<Vec<_>>()
        })?;
        let entry = analysis
            .setup_flow
            .as_ref()
            .map(|flow| flow.root)
            .ok_or_else(|| {
                vec![Diagnostic {
                    graph_id,
                    error: Error::InvalidCodegen {
                        node_id: signature.id,
                        message: "Event processing requires an Inputs node".to_owned(),
                    },
                }]
            })?;
        let emits = analysis
            .lowered
            .values()
            .any(|node| matches!(node, LoweredNode::Emit { .. }));
        sites.extend(render_event_body(
            analysis,
            entry,
            &signature.parameters,
            symbols.symbol(signature),
            false,
            output,
        )?);
        emits
    } else {
        true
    };

    if let Some(handler) = handler {
        let analysis =
            validation::analyze_event(project, registry, handler.id()).map_err(|errors| {
                errors
                    .into_iter()
                    .map(|error| Diagnostic {
                        graph_id: project.id(),
                        error,
                    })
                    .collect::<Vec<_>>()
            })?;
        let handler_sites = render_event_body(
            analysis,
            handler.id(),
            signature.event_payload(),
            &symbols.handler_symbol(signature),
            signature.processes_event(),
            output,
        )?;
        if emits {
            sites.extend(handler_sites);
        }
    }
    Ok(sites)
}

fn render_event_body(
    analysis: Analysis<'_>,
    entry: Uuid,
    parameters: &[RoutineParameter],
    name: &str,
    private: bool,
    output: &mut Routines,
) -> Result<Vec<CallSite>, Vec<Diagnostic>> {
    let graph_id = analysis.graph.id();
    let sites = call_sites(&analysis);
    let report = |error| vec![Diagnostic { graph_id, error }];
    let mut context = Context::new(analysis).map_err(report)?;
    let arguments: Vec<_> = parameters
        .iter()
        .zip(argument_names(parameters))
        .map(|(parameter, name)| {
            context.set_parameter(entry, parameter.id.to_string(), name.clone());
            format!("{} {name}", cpp_type(parameter.data_type).cpp())
        })
        .collect();
    context.prepare().map_err(report)?;
    let mut body = String::new();
    local_declarations(&mut body, &context.setup_declarations);
    body.push_str(&chain(&context, context.setup_flow.as_ref()).map_err(report)?);
    let linkage = if private { "static " } else { "" };
    let prototype = format!("{linkage}void {name}({})", arguments.join(", "));
    let prototypes = if private {
        &mut output.events.private_prototypes
    } else {
        &mut output.events.header
    };
    prototypes.push_str(&format!("{prototype};\n"));
    output
        .events
        .source
        .push_str(&format!("{prototype} {{\n{body}}}\n\n"));
    output.events.collect_context(&context);
    output.setup_initializers.extend(context.setup);
    output.modules.extend(context.used_modules);
    Ok(sites)
}

fn analyze_function<'a>(
    routine: &'a Routine,
    project: &'a Graph,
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

fn find_cycle(calls: &BTreeMap<Uuid, Vec<CallSite>>) -> Option<(Uuid, Uuid)> {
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
                for site in calls.get(&id).into_iter().flatten() {
                    stack.push((site.target, Some((site.graph_id, site.node_id)), false));
                }
            }
        }
    }
    None
}
