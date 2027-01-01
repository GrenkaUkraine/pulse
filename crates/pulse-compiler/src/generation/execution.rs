use crate::{
    context::{Context, ReuseScope},
    control_flow::ControlFlow,
    error::Error,
    structured_flow::{Instruction, StructuredFlow},
};
use pulse_codegen::model::LoweredNode;
use std::collections::HashMap;
use uuid::Uuid;

enum Step {
    Block(usize, usize),
    Instruction(usize, usize, usize),
    Else(usize),
    Close(usize),
}

pub(super) fn chain(context: &Context<'_>, flow: Option<&ControlFlow>) -> Result<String, Error> {
    let Some(flow) = flow else {
        return Ok(String::new());
    };
    match StructuredFlow::new(context, flow)? {
        Some(plan) => structured_chain(context, &plan),
        None => merged_chain(context, flow),
    }
}

fn structured_chain(context: &Context<'_>, plan: &StructuredFlow) -> Result<String, Error> {
    let mut source = String::new();
    let mut scopes = plan
        .blocks
        .iter()
        .map(|block| {
            let snippets = block
                .iter()
                .filter_map(|item| match item {
                    Instruction::Node(id)
                        if matches!(context.lowered[id], LoweredNode::Entry { .. }) =>
                    {
                        None
                    }
                    Instruction::Node(id) => Some(context.statement(*id)),
                    Instruction::Branch { node_id, .. } => Some(context.condition(*node_id)),
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(context.reuse_scope(snippets))
        })
        .collect::<Result<Vec<_>, Error>>()?;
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
                Instruction::Node(id) => match &context.lowered[id] {
                    LoweredNode::Entry { .. } => {}
                    LoweredNode::Statement { .. }
                    | LoweredNode::Return { .. }
                    | LoweredNode::Emit { .. } => {
                        let code = with_reuse(
                            &mut source,
                            indent,
                            &mut scopes[block],
                            context.statement(*id)?,
                        );
                        line(&mut source, indent, &code);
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
                    let condition = with_reuse(
                        &mut source,
                        indent,
                        &mut scopes[block],
                        context.condition(*node_id)?,
                    );
                    line(&mut source, indent, &format!("if ({condition}) {{"));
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

pub(super) fn line(source: &mut String, indent: usize, value: &str) {
    let prefix = "    ".repeat(indent);
    for line in value.split('\n') {
        source.push_str(&prefix);
        source.push_str(line);
        source.push('\n');
    }
}

fn merged_chain(context: &Context<'_>, flow: &ControlFlow) -> Result<String, Error> {
    let labels: HashMap<_, _> = flow
        .nodes
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, format!("pulse_step_{index}")))
        .collect();
    let mut source = String::new();
    jump(&mut source, 1, Some(flow.root), &labels);
    for id in &flow.nodes {
        line(&mut source, 1, &format!("{}: {{", labels[id]));
        match &context.lowered[id] {
            LoweredNode::Entry { next, .. } => {
                jump(&mut source, 2, context.next(*id, next), &labels)
            }
            LoweredNode::Statement { next, .. } => {
                local_code(context, &mut source, 2, context.statement(*id)?);
                jump(&mut source, 2, context.next(*id, next), &labels);
            }
            LoweredNode::Return { .. } | LoweredNode::Emit { .. } => {
                local_code(context, &mut source, 2, context.statement(*id)?);
            }
            LoweredNode::Branch {
                when_true,
                when_false,
                ..
            } => {
                let code = context.condition(*id)?;
                let condition = with_reuse(&mut source, 2, &mut context.reuse_scope([code]), code);
                line(&mut source, 2, &format!("if ({condition}) {{"));
                jump(&mut source, 3, context.next(*id, when_true), &labels);
                line(&mut source, 2, "} else {");
                jump(&mut source, 3, context.next(*id, when_false), &labels);
                line(&mut source, 2, "}");
            }
            LoweredNode::Boundary
            | LoweredNode::Expression { .. }
            | LoweredNode::RoutineCall { .. } => {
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

fn with_reuse(
    source: &mut String,
    indent: usize,
    scope: &mut ReuseScope<'_>,
    code: &str,
) -> String {
    let (declarations, code) = scope.render(code);
    for declaration in declarations {
        line(source, indent, &declaration);
    }
    code
}

fn local_code(context: &Context<'_>, source: &mut String, indent: usize, code: &str) {
    let code = with_reuse(source, indent, &mut context.reuse_scope([code]), code);
    line(source, indent, &code);
}

fn jump(source: &mut String, indent: usize, next: Option<Uuid>, labels: &HashMap<Uuid, String>) {
    match next {
        Some(next) => line(source, indent, &format!("goto {};", labels[&next])),
        None => line(source, indent, "return;"),
    }
}
