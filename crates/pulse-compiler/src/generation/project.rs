use super::{
    GeneratedProject,
    execution::{chain, line},
};
use crate::{
    context::{Context, constant_or_pin},
    error::Error,
    validation,
};
use pulse_core::{graph::Graph, project::PinMode, variable::VariableStorage};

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
    for declaration in routines.main_declarations {
        if !context.declarations.contains(&declaration) {
            context.declarations.push(declaration);
        }
    }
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
    let mut headers =
        std::collections::BTreeSet::from(["Arduino.h".to_owned(), "stdint.h".to_owned()]);
    headers.extend(modules.headers);
    if !routines.function_header.is_empty() {
        headers.insert("pulse_functions.h".to_owned());
        let includes = headers
            .iter()
            .map(|header| format!("#include <{header}>\n"))
            .collect::<String>();
        modules.files.insert(
            "include/pulse_functions.h".to_owned(),
            routines.function_header,
        );
        modules.files.insert(
            "src/pulse_functions.cpp".to_owned(),
            format!("{includes}\n{}", routines.function_source),
        );
    }
    let mut source = headers
        .into_iter()
        .map(|header| format!("#include <{header}>\n"))
        .collect::<String>();
    source.push('\n');
    for variable in graph.variables() {
        let constant = constant_or_pin(variable.initial_value().clone())
            .expect("variables do not support board pins");
        let cpp_type = constant.data_type().cpp();
        let initial = constant.code();
        let name = &context.variable_names[&variable.id()];
        let declaration = match variable.storage() {
            VariableStorage::Variable => format!("static {cpp_type} {name} = {initial};"),
            VariableStorage::Constant => format!("static const {cpp_type} {name} = {initial};"),
            VariableStorage::Constexpr => {
                format!("static constexpr {cpp_type} {name} = {initial};")
            }
            VariableStorage::Macro => {
                if matches!(constant, pulse_codegen::expression::Constant::String(_)) {
                    format!("#define {name} ({cpp_type}({initial}))")
                } else {
                    format!("#define {name} ({initial})")
                }
            }
        };
        source.push_str(&declaration);
        source.push('\n');
    }
    if !graph.variables().is_empty() {
        source.push('\n');
    }
    for declaration in &context.declarations {
        source.push_str(declaration);
        source.push('\n');
    }
    if !context.declarations.is_empty() {
        source.push('\n');
    }
    if !routines.event_prototypes.is_empty() {
        source.push_str(&routines.event_prototypes);
        source.push('\n');
    }
    source.push_str(&routines.main_source);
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

pub(super) fn local_declarations(source: &mut String, declarations: &[String]) {
    for declaration in declarations {
        line(source, 1, declaration);
    }
    if !declarations.is_empty() {
        source.push('\n');
    }
}
