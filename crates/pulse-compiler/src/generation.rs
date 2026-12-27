use crate::{context::Context, error::Error, validation};
use pulse_core::{graph::Graph, project::PinMode};
use pulse_nodes::codegen::Codegen;
use std::collections::HashSet;
use uuid::Uuid;

enum Step {
    Node(Uuid, usize),
    Else(usize),
    Close(usize),
}

pub fn generate(graph: &Graph) -> Result<String, Error> {
    let validated = validation::validate(graph)?;
    let board = graph.project().board().unwrap();
    if board.target.backend != "arduino" {
        return Err(Error::UnsupportedBackend(board.target.backend.clone()));
    }
    let mut context = Context::new(graph, board, &validated.nodes)?;
    context.prepare()?;
    let mut source = String::from("#include <Arduino.h>\n#include <stdint.h>\n\n");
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
    Ok(source)
}

fn chain(context: &Context<'_>, root: Option<Uuid>) -> Result<String, Error> {
    let mut source = String::new();
    let mut stack = Vec::new();
    if let Some(root) = root {
        stack.push(Step::Node(root, 1));
    }
    while let Some(step) = stack.pop() {
        match step {
            Step::Else(indent) => line(&mut source, indent, "} else {"),
            Step::Close(indent) => line(&mut source, indent, "}"),
            Step::Node(id, indent) => match &context.definitions[&id].codegen {
                Codegen::Entry { next, .. } => {
                    if let Some(next) = context.next(id, next) {
                        stack.push(Step::Node(next, indent));
                    }
                }
                Codegen::Statement { template, next, .. } => {
                    let body = context.render(id, template)?;
                    for statement in body.trim_end().lines() {
                        line(&mut source, indent, statement);
                    }
                    if let Some(next) = context.next(id, next) {
                        stack.push(Step::Node(next, indent));
                    }
                }
                Codegen::Branch {
                    condition,
                    branches,
                    ..
                } => {
                    let condition = context.input(id, condition)?;
                    line(&mut source, indent, &format!("if ({}) {{", condition.code));
                    stack.push(Step::Close(indent));
                    if let Some(next) = context.next(id, &branches.when_false) {
                        stack.push(Step::Node(next, indent + 1));
                    }
                    stack.push(Step::Else(indent));
                    if let Some(next) = context.next(id, &branches.when_true) {
                        stack.push(Step::Node(next, indent + 1));
                    }
                }
                Codegen::Expression { .. } => {
                    return Err(Error::InvalidCodegen {
                        node_id: id,
                        message: "expression cannot appear in an execution chain".to_owned(),
                    });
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
