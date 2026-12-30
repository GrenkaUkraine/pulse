use crate::{error::Error, template};
use pulse_core::{
    board::BoardDefinition,
    graph::Graph,
    port::{DataType, PortKind},
    value::Value,
};
use pulse_nodes::{
    catalog,
    codegen::{Codegen, OutputStorage},
    definition::NodeDefinition,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write,
};
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct Expression {
    pub code: String,
    pub value: Option<Value>,
}

pub(crate) struct Context<'a> {
    registry: &'a pulse_codegen::registry::Registry,
    pub graph: &'a Graph,
    pub board: &'a BoardDefinition,
    pub definitions: BTreeMap<Uuid, NodeDefinition>,
    pub declarations: Vec<String>,
    pub variable_names: HashMap<Uuid, String>,
    pub used_modules: BTreeSet<String>,
    statements: HashMap<Uuid, (String, String)>,
    inputs: HashMap<(Uuid, String), (Uuid, String)>,
    execution: HashMap<(Uuid, String), Uuid>,
    expressions: HashMap<(Uuid, String), Expression>,
    order: Vec<Uuid>,
}

impl<'a> Context<'a> {
    pub fn new(
        graph: &'a Graph,
        board: &'a BoardDefinition,
        nodes: &[Uuid],
        registry: &'a pulse_codegen::registry::Registry,
    ) -> Result<Self, Error> {
        let definitions: BTreeMap<_, _> = nodes
            .iter()
            .map(|id| {
                let node = graph.get_node(*id).unwrap();
                Ok((
                    *id,
                    catalog::find(node.node_type())
                        .unwrap()
                        .resolve(node.pin_groups())
                        .map_err(|message| Error::InvalidCodegen {
                            node_id: *id,
                            message,
                        })?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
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
        let mut expressions = HashMap::new();
        let mut declarations = Vec::new();
        for (id, definition) in &definitions {
            if let Codegen::Statement { outputs, .. } = &definition.codegen {
                for (port_id, output) in outputs {
                    let port = definition
                        .ports
                        .iter()
                        .find(|port| port.id == *port_id)
                        .unwrap();
                    let data_type = port.data_type.as_ref().unwrap();
                    let cpp_type = match data_type {
                        DataType::Bool => "bool",
                        DataType::Int => "int64_t",
                        _ => {
                            return Err(Error::UnsupportedDataType {
                                node_id: *id,
                                port_id: port_id.clone(),
                                data_type: data_type.clone(),
                            });
                        }
                    };
                    match output.storage {
                        OutputStorage::Temporary => {
                            let name = format!("pulse_value_{}", declarations.len());
                            declarations.push(format!("static {cpp_type} {name};"));
                            expressions.insert(
                                (*id, port_id.clone()),
                                Expression {
                                    code: name,
                                    value: None,
                                },
                            );
                        }
                    }
                }
            }
        }
        Ok(Self {
            registry,
            graph,
            board,
            definitions,
            declarations,
            variable_names: crate::symbols::variable_names(graph.variables()),
            used_modules: BTreeSet::new(),
            statements: HashMap::new(),
            inputs,
            execution,
            expressions,
            order,
        })
    }

    pub fn prepare(&mut self) -> Result<(), Error> {
        match self.prepare_diagnostics().into_iter().next() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    pub fn prepare_diagnostics(&mut self) -> Vec<Error> {
        let mut errors = Vec::new();
        let mut needs_clamp = false;
        for id in &self.order {
            let definition = &self.definitions[id];
            for port in &definition.ports {
                if let Some(range) = &port.range {
                    match self.input(*id, &port.id) {
                        Ok(Expression {
                            value: Some(Value::Int(value)),
                            ..
                        }) => {
                            if value < range.min || value > range.max {
                                errors.push(Error::ValueOutOfRange {
                                    node_id: *id,
                                    port_id: port.id.clone(),
                                    value,
                                    min: range.min,
                                    max: range.max,
                                });
                            }
                        }
                        Ok(Expression { value: None, .. }) => needs_clamp = true,
                        Ok(_) => errors.push(Error::UnresolvedRange {
                            node_id: *id,
                            port_id: port.id.clone(),
                        }),
                        Err(error) => errors.push(error),
                    }
                }
            }
            if let Codegen::Registered(spec) = &definition.codegen {
                let node = self.graph.get_node(*id).unwrap();
                let groups = if node.pin_groups().is_empty() {
                    definition.initial_groups()
                } else {
                    node.pin_groups().clone()
                };
                let lowered = self
                    .registry
                    .lower(spec, &pulse_nodes::pin_groups::identities(&groups));
                match lowered.and_then(|lowered| {
                    let result = lowered.expression().render(&mut |port| {
                        let value = self.input(*id, port).map_err(|error| error.to_string())?;
                        Ok(pulse_codegen::expression::Rendered {
                            code: value.code,
                            constant: match value.value {
                                Some(Value::Int(value)) => Some(value),
                                _ => None,
                            },
                            needs_add_helper: false,
                        })
                    })?;
                    Ok((lowered, result))
                }) {
                    Ok((lowered, result)) => {
                        self.used_modules.extend(lowered.expression().modules());
                        if result.needs_add_helper
                            && !self
                                .declarations
                                .iter()
                                .any(|line| line == pulse_codegen::expression::ADD_HELPER)
                        {
                            self.declarations
                                .push(pulse_codegen::expression::ADD_HELPER.to_owned());
                        }
                        match lowered {
                            pulse_codegen::registry::LoweredNode::Expression { output, .. } => {
                                self.expressions.insert(
                                    (*id, output),
                                    Expression {
                                        code: result.code,
                                        value: result.constant.map(Value::Int),
                                    },
                                );
                            }
                            pulse_codegen::registry::LoweredNode::Statement { next, .. } => {
                                self.statements
                                    .insert(*id, (format!("{};", result.code), next));
                            }
                        }
                    }
                    Err(message) => errors.push(Error::InvalidCodegen {
                        node_id: *id,
                        message,
                    }),
                }
            }
            if let Codegen::Expression { output, template } = &definition.codegen {
                let code = match self.render(*id, template) {
                    Ok(code) => code,
                    Err(error) => {
                        errors.push(error);
                        continue;
                    }
                };
                let source = catalog::template(template).unwrap().trim();
                let value = if let Some(parameter) = source
                    .strip_prefix("{{")
                    .and_then(|source| source.strip_suffix("}}"))
                {
                    match parameter.trim().split_once('.') {
                        Some(("value", port)) => match self.local_value(*id, port) {
                            Ok(expression) => expression.value,
                            Err(error) => {
                                errors.push(error);
                                continue;
                            }
                        },
                        Some(("input", port)) => match self.input(*id, port) {
                            Ok(expression) => expression.value,
                            Err(error) => {
                                errors.push(error);
                                continue;
                            }
                        },
                        _ => None,
                    }
                } else {
                    None
                };
                self.expressions.insert(
                    (*id, output.clone()),
                    Expression {
                        code: format!("({})", code.trim()),
                        value,
                    },
                );
            }
        }
        if needs_clamp {
            self.declarations.push("static int64_t pulse_clamp_int(int64_t value, int64_t lower, int64_t upper) { return value < lower ? lower : value > upper ? upper : value; }".to_owned());
        }
        errors
    }

    pub fn input(&self, node_id: Uuid, port_id: &str) -> Result<Expression, Error> {
        let mut expression = if let Some(source) = self.inputs.get(&(node_id, port_id.to_owned())) {
            self.expressions
                .get(source)
                .cloned()
                .ok_or_else(|| Error::InvalidCodegen {
                    node_id,
                    message: format!("source of input {port_id} has no generated expression"),
                })
        } else {
            self.local_value(node_id, port_id)
        }?;
        if expression.value.is_none()
            && let Some(range) = self.definitions[&node_id]
                .ports
                .iter()
                .find(|port| port.id == port_id)
                .and_then(|port| port.range.as_ref())
        {
            let literal = |value| {
                if value == i64::MIN {
                    "(-9223372036854775807LL - 1LL)".to_owned()
                } else {
                    format!("{value}LL")
                }
            };
            expression.code = format!(
                "pulse_clamp_int({}, {}, {})",
                expression.code,
                literal(range.min),
                literal(range.max)
            );
        }
        Ok(expression)
    }

    pub fn registered_statement(&self, node_id: Uuid) -> Result<(&str, &str), Error> {
        self.statements
            .get(&node_id)
            .map(|(code, next)| (code.as_str(), next.as_str()))
            .ok_or_else(|| Error::InvalidCodegen {
                node_id,
                message: "Expression cannot be used in execution flow".to_owned(),
            })
    }
    pub fn next(&self, node_id: Uuid, port_id: &str) -> Option<Uuid> {
        self.execution.get(&(node_id, port_id.to_owned())).copied()
    }

    pub fn render(&self, node_id: Uuid, path: &str) -> Result<String, Error> {
        let source = catalog::template(path).ok_or_else(|| Error::InvalidTemplate {
            node_id,
            path: path.to_owned(),
            message: "template not found".to_owned(),
        })?;
        template::render(
            node_id,
            path,
            source,
            |namespace, port_id| match namespace {
                "project" if port_id == "serial_baud_rate" => Ok(format!(
                    "{}UL",
                    self.graph.project().resolved_serial_baud_rate()
                )),
                "variable" if port_id == "value" => {
                    let id = self
                        .graph
                        .get_node(node_id)
                        .and_then(|node| node.variable_id())
                        .ok_or_else(|| Error::InvalidCodegen {
                            node_id,
                            message: "Variable reference is missing".to_owned(),
                        })?;
                    self.variable_names
                        .get(&id)
                        .cloned()
                        .ok_or_else(|| Error::InvalidCodegen {
                            node_id,
                            message: "Variable reference is missing".to_owned(),
                        })
                }
                "input" => Ok(self.input(node_id, port_id)?.code),
                "value" => Ok(self.local_value(node_id, port_id)?.code),
                "output" => self
                    .expressions
                    .get(&(node_id, port_id.to_owned()))
                    .map(|expression| expression.code.clone())
                    .ok_or_else(|| Error::InvalidCodegen {
                        node_id,
                        message: format!("output {port_id} has no allocated storage"),
                    }),
                _ => Err(Error::InvalidTemplate {
                    node_id,
                    path: path.to_owned(),
                    message: format!("unknown namespace: {namespace}"),
                }),
            },
        )
    }

    fn local_value(&self, node_id: Uuid, port_id: &str) -> Result<Expression, Error> {
        let node = self.graph.get_node(node_id).unwrap();
        let value = node
            .values()
            .get(port_id)
            .ok_or_else(|| Error::MissingValue {
                node_id,
                port_id: port_id.to_owned(),
            })?;
        let code = match value {
            Value::Bool(value) => value.to_string(),
            Value::Int(i64::MIN) => "(-9223372036854775807LL - 1LL)".to_owned(),
            Value::Int(value) => format!("{value}LL"),
            Value::Pin(id) => self
                .board
                .pin(id)
                .map(|pin| pin.code.clone())
                .ok_or_else(|| Error::InvalidPin {
                    node_id,
                    port_id: port_id.to_owned(),
                    pin: id.clone(),
                })?,
            Value::String(value) => string_literal(value),
            Value::Float(value) => format!("{value:.17e}"),
        };
        Ok(Expression {
            code,
            value: Some(value.clone()),
        })
    }
}

pub(crate) fn string_literal(value: &str) -> String {
    let mut literal = String::from("\"");
    for byte in value.bytes() {
        match byte {
            b'"' => literal.push_str("\\\""),
            b'\\' => literal.push_str("\\\\"),
            b'?' => literal.push_str("\\?"),
            b'\n' => literal.push_str("\\n"),
            b'\r' => literal.push_str("\\r"),
            b'\t' => literal.push_str("\\t"),
            0x20..=0x7e => literal.push(char::from(byte)),
            _ => write!(literal, "\\{byte:03o}").expect("write string literal"),
        }
    }
    literal.push('"');
    literal
}
