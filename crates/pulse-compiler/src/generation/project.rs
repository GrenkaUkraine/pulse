use super::{
    GeneratedProject,
    execution::{chain, line},
    routines::RoutineFile,
};
use crate::{
    context::{Context, constant_or_pin},
    error::Error,
    validation,
};
use pulse_core::{graph::Graph, project::PinMode, variable::VariableStorage};
use std::collections::BTreeSet;

pub fn generate_project_with_registry(
    graph: &Graph,
    registry: &pulse_codegen::registry::Registry,
) -> Result<GeneratedProject, Error> {
    let analysis = validation::analyze(graph, registry)
        .map_err(|errors| errors.into_iter().next().expect("non-empty error report"))?;
    let mut context = Context::new(analysis)?;
    let board = context.board;
    context.prepare()?;
    let routines =
        super::routines::render(graph, registry).map_err(|mut errors| errors.remove(0).error)?;
    context
        .used_modules
        .extend(routines.modules.iter().cloned());
    for initializer in routines.setup_initializers {
        if !context.setup.contains(&initializer) {
            context.setup.push(initializer);
        }
    }
    let mut modules = registry
        .module_files(&context.used_modules, &board.target.backend)
        .map_err(|message| Error::InvalidCodegen {
            node_id: context
                .definitions
                .keys()
                .next()
                .copied()
                .unwrap_or(graph.id()),
            message,
        })?;
    let mut headers = BTreeSet::from(["Arduino.h".to_owned(), "stdint.h".to_owned()]);
    headers.extend(modules.headers);
    let units = [
        ("pulse_functions", routines.functions),
        ("pulse_events", routines.events),
    ];
    for (name, unit) in &units {
        if !unit.header.is_empty() {
            headers.insert(format!("{name}.h"));
        }
    }
    let (variables, shared_variables) = project_variables(graph, &context, &units);
    for (name, unit) in units {
        if unit.header.is_empty() {
            continue;
        }
        let mut source = includes(&headers, !unit.variables.is_empty());
        if !unit.private_prototypes.is_empty() {
            source.push_str(&unit.private_prototypes);
            source.push('\n');
        }
        if !unit.declarations.is_empty() {
            for declaration in unit.declarations {
                source.push_str(&declaration);
                source.push('\n');
            }
            source.push('\n');
        }
        source.push_str(&unit.source);
        modules
            .files
            .insert(format!("include/{name}.h"), unit.header);
        modules.files.insert(format!("src/{name}.cpp"), source);
    }
    let mut source = includes(&headers, !shared_variables.is_empty());
    if !shared_variables.is_empty() {
        modules.files.insert(
            "include/pulse_project.h".to_owned(),
            format!(
                "#pragma once\n#include <Arduino.h>\n#include <stdint.h>\n\n{shared_variables}"
            ),
        );
    }
    if !variables.is_empty() {
        source.push_str(&variables);
        source.push('\n');
    }
    for declaration in &context.declarations {
        source.push_str(declaration);
        source.push('\n');
    }
    if !context.declarations.is_empty() {
        source.push('\n');
    }
    source.push_str("void setup() {\n");
    local_declarations(&mut source, &context.setup_declarations);
    for pin in &board.pins {
        let mode = match graph.project().pin_mode(&pin.id).unwrap_or(PinMode::Unused) {
            PinMode::Unused => continue,
            PinMode::Input => "INPUT",
            PinMode::Output => "OUTPUT",
            PinMode::InputPullup => "INPUT_PULLUP",
        };
        line(&mut source, 1, &format!("pinMode({}, {mode});", pin.code));
    }
    for initializer in &context.setup {
        for statement in initializer.lines() {
            line(&mut source, 1, statement);
        }
    }
    source.push_str(&chain(&context, context.setup_flow.as_ref())?);
    source.push_str("}\n\nvoid loop() {\n");
    local_declarations(&mut source, &context.loop_declarations);
    source.push_str(&chain(&context, context.loop_flow.as_ref())?);
    source.push_str("}\n");
    Ok(GeneratedProject {
        source,
        files: modules.files,
        libraries: modules.libraries.into_iter().collect(),
    })
}

fn includes(headers: &BTreeSet<String>, shared_variables: bool) -> String {
    let mut source = headers
        .iter()
        .map(|header| format!("#include <{header}>\n"))
        .collect::<String>();
    if shared_variables {
        source.push_str("#include <pulse_project.h>\n");
    }
    source.push('\n');
    source
}

fn project_variables(
    graph: &Graph,
    context: &Context<'_>,
    units: &[(&str, RoutineFile)],
) -> (String, String) {
    let mut definitions = String::new();
    let mut shared_declarations = String::new();
    for variable in graph.variables() {
        let constant = constant_or_pin(variable.initial_value().clone())
            .expect("variables do not support board pins");
        let cpp_type = constant.data_type().cpp();
        let initial = constant.code();
        let id = variable.id();
        let name = &context.variable_names[&id];
        let shared = units.iter().any(|(_, unit)| unit.variables.contains(&id));
        match variable.storage() {
            VariableStorage::Variable | VariableStorage::Constant => {
                let qualifier = if variable.storage() == VariableStorage::Constant {
                    "const "
                } else {
                    ""
                };
                let declaration = format!("{qualifier}{cpp_type} {name}");
                let linkage = if shared {
                    shared_declarations.push_str(&format!("extern {declaration};\n"));
                    ""
                } else {
                    "static "
                };
                definitions.push_str(&format!("{linkage}{declaration} = {initial};\n"));
            }
            storage @ (VariableStorage::Constexpr | VariableStorage::Macro) => {
                let target = if shared {
                    &mut shared_declarations
                } else {
                    &mut definitions
                };
                if storage == VariableStorage::Constexpr {
                    target.push_str(&format!(
                        "static constexpr {cpp_type} {name} = {initial};\n"
                    ));
                } else {
                    let value =
                        if matches!(constant, pulse_codegen::expression::Constant::String(_)) {
                            format!("{cpp_type}({initial})")
                        } else {
                            initial
                        };
                    target.push_str(&format!("#define {name} ({value})\n"));
                }
            }
        }
    }
    (definitions, shared_declarations)
}

pub(super) fn local_declarations(source: &mut String, declarations: &[String]) {
    for declaration in declarations {
        line(source, 1, declaration);
    }
    if !declarations.is_empty() {
        source.push('\n');
    }
}
