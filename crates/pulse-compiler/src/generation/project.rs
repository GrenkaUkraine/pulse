use super::{
    GeneratedProject,
    execution::{chain, line},
};
use crate::{context::Context, error::Error, validation};
use pulse_core::{graph::Graph, project::PinMode};

pub fn generate_project_with_registry(
    graph: &Graph,
    registry: &pulse_codegen::registry::Registry,
) -> Result<GeneratedProject, Error> {
    let validated = validation::validate(graph)?;
    let board = graph.project().board().unwrap();
    if board.target.backend != "arduino" {
        return Err(Error::UnsupportedBackend(board.target.backend.clone()));
    }
    let mut context = Context::new(graph, board, &validated.nodes, registry)?;
    context.prepare()?;
    let modules = registry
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
    let mut source = headers
        .into_iter()
        .map(|header| format!("#include <{header}>\n"))
        .collect::<String>();
    source.push('\n');
    for variable in graph.variables() {
        let (cpp_type, initial) = match variable.initial_value() {
            pulse_core::value::Value::Bool(value) => ("bool", value.to_string()),
            pulse_core::value::Value::Int(i64::MIN) => {
                ("int64_t", "(-9223372036854775807LL - 1LL)".to_owned())
            }
            pulse_core::value::Value::Int(value) => ("int64_t", format!("{value}LL")),
            pulse_core::value::Value::Float(value) => ("double", format!("{value:.17e}")),
            pulse_core::value::Value::String(value) => {
                ("String", crate::context::string_literal(value))
            }
            pulse_core::value::Value::Pin(_) => unreachable!("variables do not support board pins"),
        };
        source.push_str(&format!(
            "static {cpp_type} {} = {initial};\n",
            context.variable_names[&variable.id()]
        ));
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
    source.push_str(&chain(&context, validated.setup)?);
    source.push_str("}\n\nvoid loop() {\n");
    local_declarations(&mut source, &context.loop_declarations);
    source.push_str(&chain(&context, validated.loop_entry)?);
    source.push_str("}\n");
    Ok(GeneratedProject {
        source,
        files: modules.files,
        libraries: modules.libraries.into_iter().collect(),
    })
}

fn local_declarations(source: &mut String, declarations: &[String]) {
    for declaration in declarations {
        line(source, 1, declaration);
    }
    if !declarations.is_empty() {
        source.push('\n');
    }
}
