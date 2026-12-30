use super::{Context, Expression};
use crate::error::Error;
use pulse_codegen::{
    model::{LoweredNode, Statement},
    module::Type,
};
use pulse_core::{board::BoardDefinition, graph::Graph, port::PortKind};
use pulse_nodes::catalog;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

impl<'a> Context<'a> {
    pub fn new(
        graph: &'a Graph,
        board: &'a BoardDefinition,
        nodes: &[Uuid],
        registry: &'a pulse_codegen::registry::Registry,
    ) -> Result<Self, Error> {
        let mut definitions = BTreeMap::new();
        let mut lowered = BTreeMap::new();
        for id in nodes {
            let node = graph.get_node(*id).unwrap();
            let definition = catalog::find(node.node_type())
                .unwrap()
                .resolve(node.pin_groups())
                .map_err(|message| Error::InvalidCodegen {
                    node_id: *id,
                    message,
                })?;
            let groups = if node.pin_groups().is_empty() {
                definition.initial_groups()
            } else {
                node.pin_groups().clone()
            };
            let model = registry
                .lower(
                    &definition.codegen,
                    &pulse_nodes::pin_groups::identities(&groups),
                )
                .map_err(|message| Error::InvalidCodegen {
                    node_id: *id,
                    message,
                })?;
            definitions.insert(*id, definition);
            lowered.insert(*id, model);
        }
        let mut inputs = HashMap::new();
        let mut execution = HashMap::new();
        let mut dependencies: HashMap<_, usize> = nodes.iter().map(|id| (*id, 0)).collect();
        let mut consumers = HashMap::<Uuid, Vec<Uuid>>::new();
        for edge in graph.connections() {
            if !definitions.contains_key(&edge.from_node())
                || !definitions.contains_key(&edge.to_node())
            {
                continue;
            }
            let source = graph
                .get_node(edge.from_node())
                .unwrap()
                .get_port(edge.from_port())
                .unwrap();
            let input = (edge.to_node(), edge.to_port().to_owned());
            let output = (edge.from_node(), edge.from_port().to_owned());
            match source.kind() {
                PortKind::Data => {
                    if inputs.insert(input, output).is_some() {
                        return Err(Error::MultipleConnections {
                            node_id: edge.to_node(),
                            port_id: edge.to_port().to_owned(),
                        });
                    }
                    *dependencies.get_mut(&edge.to_node()).unwrap() += 1;
                    consumers
                        .entry(edge.from_node())
                        .or_default()
                        .push(edge.to_node());
                }
                PortKind::Execution => {
                    if execution.insert(output, edge.to_node()).is_some() {
                        return Err(Error::MultipleConnections {
                            node_id: edge.from_node(),
                            port_id: edge.from_port().to_owned(),
                        });
                    }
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
        if order.len() != nodes.len() {
            let node_id = nodes
                .iter()
                .find(|id| dependencies[id] > 0)
                .copied()
                .unwrap();
            return Err(Error::Cycle {
                node_id,
                port_id: None,
                kind: PortKind::Data,
            });
        }
        crate::liveness::prune(&mut lowered, &inputs, &order);
        order.retain(|id| lowered.contains_key(id));
        let storage = crate::storage::Storage::new(graph, &lowered, &inputs);
        let mut expressions = HashMap::new();
        let mut declarations = Vec::new();
        let mut setup_declarations = Vec::new();
        let mut loop_declarations = Vec::new();
        let mut value_index = 0;
        for (id, model) in &lowered {
            if let LoweredNode::Statement { body, .. } = model {
                for statement in body {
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
                        if storage.persistent.contains(&(*id, output.clone())) {
                            declarations.push(format!("static {} {name};", data_type.cpp()));
                        } else {
                            let declaration = format!("{} {name};", data_type.cpp());
                            if storage.setup.contains(id) {
                                setup_declarations.push(declaration.clone());
                            }
                            if storage.loop_body.contains(id) {
                                loop_declarations.push(declaration);
                            }
                        }
                        expressions.insert(
                            (*id, output.clone()),
                            Expression {
                                code: name,
                                value: None,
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
            order,
        })
    }
}
