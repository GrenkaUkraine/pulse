use super::{Context, Expression};
use crate::{analysis::Analysis, error::Error};
use pulse_codegen::{
    model::{LoweredNode, Statement},
    module::Type,
};
use pulse_core::port::PortKind;
use std::collections::{BTreeSet, HashMap};
use uuid::Uuid;

impl<'a> Context<'a> {
    pub fn new(analysis: Analysis<'a>) -> Result<Self, Error> {
        let Analysis {
            graph,
            board,
            definitions,
            mut lowered,
            connections,
            setup_flow,
            loop_flow,
            retain_expressions,
        } = analysis;
        if board.target.backend != "arduino" {
            return Err(Error::UnsupportedBackend(board.target.backend.clone()));
        }
        let mut inputs = HashMap::new();
        let mut execution = HashMap::new();
        let mut dependencies: HashMap<_, usize> = definitions.keys().map(|id| (*id, 0)).collect();
        let mut consumers = HashMap::<Uuid, Vec<Uuid>>::new();
        for &id in definitions.keys() {
            for edge in connections.data.get(&id).into_iter().flatten() {
                let input = (id, edge.to_port().to_owned());
                let output = (edge.from_node(), edge.from_port().to_owned());
                if inputs.insert(input, output).is_some() {
                    return Err(Error::MultipleConnections {
                        node_id: id,
                        port_id: edge.to_port().to_owned(),
                    });
                }
                *dependencies.get_mut(&id).unwrap() += 1;
                consumers.entry(edge.from_node()).or_default().push(id);
            }
            for edge in connections.execution.get(&id).into_iter().flatten() {
                if !definitions.contains_key(&edge.to_node()) {
                    continue;
                }
                let output = (id, edge.from_port().to_owned());
                if execution.insert(output, edge.to_node()).is_some() {
                    return Err(Error::MultipleConnections {
                        node_id: id,
                        port_id: edge.from_port().to_owned(),
                    });
                }
            }
        }
        let mut ready: BTreeSet<_> = dependencies
            .iter()
            .filter_map(|(id, count)| (*count == 0).then_some(*id))
            .collect();
        let mut order = Vec::new();
        while let Some(id) = ready.pop_first() {
            order.push(id);
            if let Some(nodes) = consumers.get(&id) {
                for consumer in nodes {
                    let count = dependencies.get_mut(consumer).unwrap();
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(*consumer);
                    }
                }
            }
        }
        if order.len() != definitions.len() {
            let node_id = definitions
                .keys()
                .find(|id| dependencies[id] > 0)
                .copied()
                .unwrap();
            return Err(Error::Cycle {
                node_id,
                port_id: None,
                kind: PortKind::Data,
            });
        }
        if !retain_expressions {
            crate::liveness::prune(&mut lowered, &inputs, &order);
        }
        order.retain(|id| lowered.contains_key(id));
        let persistent = crate::storage::persistent_outputs(
            setup_flow.iter().chain(&loop_flow),
            &lowered,
            &inputs,
        );
        let mut expressions = HashMap::new();
        let mut declarations = Vec::new();
        let mut setup_declarations = Vec::new();
        let mut loop_declarations = Vec::new();
        let mut allocate = |id: &Uuid, name: &str, ty: &str, persistent: bool| {
            if persistent {
                declarations.push(format!("static {ty} {name};"));
            } else {
                let declaration = format!("{ty} {name};");
                if setup_flow.as_ref().is_some_and(|flow| flow.contains(id)) {
                    setup_declarations.push(declaration.clone());
                }
                if loop_flow.as_ref().is_some_and(|flow| flow.contains(id)) {
                    loop_declarations.push(declaration);
                }
            }
        };
        let mut value_index = 0;
        for (id, model) in &lowered {
            if let LoweredNode::Statement { body, .. } = model {
                for statement in body {
                    if let Statement::CaptureRoutine {
                        result_type,
                        fields,
                        ..
                    } = statement
                    {
                        let name = format!("pulse_result_{}", id.simple());
                        allocate(
                            id,
                            &name,
                            result_type,
                            fields
                                .iter()
                                .any(|(port, _)| persistent.contains(&(*id, port.clone()))),
                        );
                        for (port, member) in fields {
                            expressions.insert(
                                (*id, port.clone()),
                                Expression {
                                    code: format!("{name}.{member}"),
                                    value: None,
                                    calls: BTreeSet::new(),
                                    stable: false,
                                },
                            );
                        }
                    }
                    if let Statement::Capture { output, expression } = statement {
                        let name = format!("pulse_value_{value_index}");
                        value_index += 1;
                        let data_type = expression.data_type();
                        if matches!(data_type, Type::Void | Type::Int64Array) {
                            return Err(Error::InvalidCodegen {
                                node_id: *id,
                                message: "Captured outputs must have scalar types".to_owned(),
                            });
                        }
                        allocate(
                            id,
                            &name,
                            data_type.cpp(),
                            persistent.contains(&(*id, output.clone())),
                        );
                        expressions.insert(
                            (*id, output.clone()),
                            Expression {
                                code: name,
                                value: None,
                                calls: BTreeSet::new(),
                                stable: false,
                            },
                        );
                    }
                }
            }
        }
        Ok(Self {
            graph,
            board,
            definitions,
            lowered,
            setup_flow,
            loop_flow,
            declarations,
            setup_declarations,
            loop_declarations,
            variable_names: crate::symbols::variable_names(graph.variables()),
            used_modules: BTreeSet::new(),
            setup: Vec::new(),
            statements: HashMap::new(),
            conditions: HashMap::new(),
            inputs,
            execution,
            expressions,
            helpers: BTreeSet::new(),
            routine_calls: HashMap::new(),
            reusable: Vec::new(),
            order,
        })
    }
}
