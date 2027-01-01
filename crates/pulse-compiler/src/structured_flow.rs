use crate::{context::Context, control_flow::ControlFlow, error::Error};
use pulse_codegen::model::LoweredNode;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub(crate) enum Instruction {
    Node(Uuid),
    Branch {
        node_id: Uuid,
        when_true: usize,
        when_false: usize,
    },
}

pub(crate) struct StructuredFlow {
    pub blocks: Vec<Vec<Instruction>>,
}

#[derive(Clone, Copy)]
enum Successors {
    Next(Option<Uuid>),
    Branch(Option<Uuid>, Option<Uuid>),
}

impl StructuredFlow {
    pub fn new(context: &Context<'_>, flow: &ControlFlow) -> Result<Option<Self>, Error> {
        let mut successors = HashMap::new();
        for id in &flow.nodes {
            let next = match &context.lowered[id] {
                LoweredNode::Entry { next, .. } | LoweredNode::Statement { next, .. } => {
                    Successors::Next(context.next(*id, next))
                }
                LoweredNode::Branch {
                    when_true,
                    when_false,
                    ..
                } => {
                    Successors::Branch(context.next(*id, when_true), context.next(*id, when_false))
                }
                LoweredNode::Return { .. } | LoweredNode::Emit { .. } => Successors::Next(None),
                LoweredNode::Boundary
                | LoweredNode::Expression { .. }
                | LoweredNode::RoutineCall { .. } => {
                    return Err(Error::InvalidCodegen {
                        node_id: *id,
                        message: "expression cannot appear in an execution chain".to_owned(),
                    });
                }
            };
            successors.insert(*id, next);
        }

        let positions: HashMap<_, _> = flow
            .nodes
            .iter()
            .enumerate()
            .map(|(index, id)| (*id, index))
            .collect();
        let mut joins = HashMap::new();
        for id in flow.nodes.iter().rev() {
            let join = match successors[id] {
                Successors::Next(next) => next,
                Successors::Branch(when_true, when_false) => {
                    common_continuation(when_true, when_false, &joins, &positions)
                }
            };
            joins.insert(*id, join);
        }
        let mut blocks = vec![Vec::new()];
        let mut pending = vec![(Some(flow.root), None, 0)];
        let mut visited = HashSet::new();
        while let Some((mut current, stop, block)) = pending.pop() {
            while current != stop {
                let Some(id) = current else {
                    return Ok(None);
                };
                if !visited.insert(id) {
                    return Ok(None);
                }
                match successors[&id] {
                    Successors::Next(next) => {
                        blocks[block].push(Instruction::Node(id));
                        current = next;
                    }
                    Successors::Branch(when_true, when_false) => {
                        let join = joins[&id];
                        let true_block = blocks.len();
                        blocks.push(Vec::new());
                        let false_block = blocks.len();
                        blocks.push(Vec::new());
                        blocks[block].push(Instruction::Branch {
                            node_id: id,
                            when_true: true_block,
                            when_false: false_block,
                        });
                        pending.push((when_false, join, false_block));
                        pending.push((when_true, join, true_block));
                        current = join;
                    }
                }
            }
        }
        Ok((visited.len() == flow.nodes.len()).then_some(Self { blocks }))
    }
}

fn common_continuation(
    mut left: Option<Uuid>,
    mut right: Option<Uuid>,
    joins: &HashMap<Uuid, Option<Uuid>>,
    positions: &HashMap<Uuid, usize>,
) -> Option<Uuid> {
    while left != right {
        let (Some(a), Some(b)) = (left, right) else {
            return None;
        };
        if positions[&a] < positions[&b] {
            left = joins[&a];
        } else {
            right = joins[&b];
        }
    }
    left
}
