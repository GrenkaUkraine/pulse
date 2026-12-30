use crate::{
    context::Context,
    control_flow::ControlFlow,
    error::Error,
    structured_flow::{Instruction, StructuredFlow},
    validation,
};
use pulse_core::{graph::Graph, project::PinMode};
use pulse_nodes::codegen::Codegen;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

enum Step {
    Block(usize, usize),
    Instruction(usize, usize, usize),
    Else(usize),
    Close(usize),
}

pub struct GeneratedProject {
    pub source: String,
    pub files: std::collections::BTreeMap<String, String>,
    pub libraries: Vec<String>,
}

pub fn generate_project(graph: &Graph) -> Result<GeneratedProject, Error> {
    generate_project_with_registry(graph, pulse_nodes::registry::standard())
}

pub fn generate(graph: &Graph) -> Result<String, Error> {
    generate_with_registry(graph, pulse_nodes::registry::standard())
}

pub fn generate_with_registry(
    graph: &Graph,
    registry: &pulse_codegen::registry::Registry,
) -> Result<String, Error> {
    Ok(generate_project_with_registry(graph, registry)?.source)
}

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
    for pin in &board.pins {
        let mode = match graph.project().pin_mode(&pin.id).unwrap_or(PinMode::Unused) {
            PinMode::Unused => continue,
            PinMode::Input => "INPUT",
            PinMode::Output => "OUTPUT",
            PinMode::InputPullup => "INPUT_PULLUP",
        };
        line(&mut source, 1, &format!("pinMode({}, {mode});", pin.code));
    }
    let mut initialized = HashSet::new();
    for (id, definition) in &context.definitions {
        if let Codegen::Statement { setup, .. } = &definition.codegen {
            for path in setup {
                let body = context.render(*id, path)?;
                if initialized.insert(body.clone()) {
                    for statement in body.trim_end().lines() {
                        line(&mut source, 1, statement);
                    }
                }
            }
        }
    }
    source.push_str(&chain(&context, validated.setup)?);
    source.push_str("}\n\nvoid loop() {\n");
    source.push_str(&chain(&context, validated.loop_entry)?);
    source.push_str("}\n");
    Ok(GeneratedProject {
        source,
        files: modules.files,
        libraries: modules.libraries.into_iter().collect(),
    })
}

fn chain(context: &Context<'_>, root: Option<Uuid>) -> Result<String, Error> {
    let Some(root) = root else {
        return Ok(String::new());
    };
    let flow = ControlFlow::new(context.graph, root).expect("validated execution flow");
    match StructuredFlow::new(context, &flow)? {
        Some(plan) => structured_chain(context, &plan),
        None => merged_chain(context, &flow),
    }
}

fn structured_chain(context: &Context<'_>, plan: &StructuredFlow) -> Result<String, Error> {
    let mut source = String::new();
    let mut stack = vec![Step::Block(0, 1)];
    while let Some(step) = stack.pop() {
        match step {
            Step::Block(block, indent) => {
                for index in (0..plan.blocks[block].len()).rev() {
                    stack.push(Step::Instruction(block, index, indent));
                }
            }
            Step::Else(indent) => line(&mut source, indent, "} else {"),
            Step::Close(indent) => line(&mut source, indent, "}"),
            Step::Instruction(block, index, indent) => match &plan.blocks[block][index] {
                Instruction::Node(id) => match &context.definitions[id].codegen {
                    Codegen::Entry { .. } => {}
                    Codegen::Statement { template, .. } => {
                        for statement in context.render(*id, template)?.trim_end().lines() {
                            line(&mut source, indent, statement);
                        }
                    }
                    Codegen::Registered(_) => {
                        let (body, _) = context.registered_statement(*id)?;
                        line(&mut source, indent, body);
                    }
                    _ => {
                        return Err(Error::InvalidCodegen {
                            node_id: *id,
                            message: "invalid statement in structured execution flow".to_owned(),
                        });
                    }
                },
                Instruction::Branch {
                    node_id,
                    when_true,
                    when_false,
                } => {
                    let Codegen::Branch { condition, .. } = &context.definitions[node_id].codegen
                    else {
                        return Err(Error::InvalidCodegen {
                            node_id: *node_id,
                            message: "invalid branch in structured execution flow".to_owned(),
                        });
                    };
                    let condition = context.input(*node_id, condition)?;
                    line(&mut source, indent, &format!("if ({}) {{", condition.code));
                    stack.push(Step::Close(indent));
                    stack.push(Step::Block(*when_false, indent + 1));
                    stack.push(Step::Else(indent));
                    stack.push(Step::Block(*when_true, indent + 1));
                }
            },
        }
    }
    Ok(source)
}

fn line(source: &mut String, indent: usize, value: &str) {
    source.push_str(&"    ".repeat(indent));
    source.push_str(value);
    source.push('\n');
}

fn merged_chain(context: &Context<'_>, flow: &ControlFlow) -> Result<String, Error> {
    let labels: HashMap<_, _> = flow
        .nodes
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, format!("pulse_step_{index}")))
        .collect();
    let mut source = String::new();
    jump(&mut source, 1, flow.nodes.first().copied(), &labels);
    for id in &flow.nodes {
        line(&mut source, 1, &format!("{}: {{", labels[id]));
        match &context.definitions[id].codegen {
            Codegen::Entry { next, .. } => jump(&mut source, 2, context.next(*id, next), &labels),
            Codegen::Statement { template, next, .. } => {
                for statement in context.render(*id, template)?.trim_end().lines() {
                    line(&mut source, 2, statement);
                }
                jump(&mut source, 2, context.next(*id, next), &labels);
            }
            Codegen::Branch {
                condition,
                branches,
                ..
            } => {
                line(
                    &mut source,
                    2,
                    &format!("if ({}) {{", context.input(*id, condition)?.code),
                );
                jump(
                    &mut source,
                    3,
                    context.next(*id, &branches.when_true),
                    &labels,
                );
                line(&mut source, 2, "} else {");
                jump(
                    &mut source,
                    3,
                    context.next(*id, &branches.when_false),
                    &labels,
                );
                line(&mut source, 2, "}");
            }
            Codegen::Registered(_) => {
                let (body, next) = context.registered_statement(*id)?;
                line(&mut source, 2, body);
                jump(&mut source, 2, context.next(*id, next), &labels);
            }
            Codegen::Expression { .. } => {
                return Err(Error::InvalidCodegen {
                    node_id: *id,
                    message: "expression cannot appear in an execution chain".to_owned(),
                });
            }
        }
        line(&mut source, 1, "}");
    }
    Ok(source)
}

fn jump(source: &mut String, indent: usize, next: Option<Uuid>, labels: &HashMap<Uuid, String>) {
    match next {
        Some(next) => line(source, indent, &format!("goto {};", labels[&next])),
        None => line(source, indent, "return;"),
    }
}
