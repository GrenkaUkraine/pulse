use crate::error::Error;
use pulse_codegen::{
    expression::{Constant, ProjectValue, Reference, Rendered},
    model::{LoweredNode, Statement},
    module::Type,
    operation::Helper,
};
use pulse_core::{board::BoardDefinition, graph::Graph, port::PortKind, value::Value};
use pulse_nodes::{catalog, definition::NodeDefinition};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

pub(crate) use pulse_codegen::expression::string_literal;
#[derive(Clone)]
pub(crate) struct Expression {
    pub code: String,
    pub value: Option<Value>,
}

pub(crate) struct Context<'a> {
    pub graph: &'a Graph,
    pub board: &'a BoardDefinition,
    pub definitions: BTreeMap<Uuid, NodeDefinition>,
    pub lowered: BTreeMap<Uuid, LoweredNode>,
    pub declarations: Vec<String>,
    pub setup_declarations: Vec<String>,
    pub loop_declarations: Vec<String>,
    pub variable_names: HashMap<Uuid, String>,
    pub used_modules: BTreeSet<String>,
    pub setup: Vec<String>,
    statements: HashMap<Uuid, String>,
    conditions: HashMap<Uuid, String>,
    inputs: HashMap<(Uuid, String), (Uuid, String)>,
    execution: HashMap<(Uuid, String), Uuid>,
    expressions: HashMap<(Uuid, String), Expression>,
    helpers: BTreeSet<Helper>,
    order: Vec<Uuid>,
}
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
    pub fn prepare(&mut self) -> Result<(), Error> {
        match self.prepare_diagnostics().into_iter().next() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
    pub fn prepare_diagnostics(&mut self) -> Vec<Error> {
        let mut errors = Vec::new();
        let mut needs_clamp = false;
        for id in self.order.clone() {
            let used_inputs: BTreeSet<_> = self.lowered[&id]
                .expressions()
                .into_iter()
                .flat_map(|expression| expression.references())
                .filter_map(|(reference, _)| match reference {
                    Reference::Input(port) => Some(port.as_str()),
                    _ => None,
                })
                .collect();
            for port in &self.definitions[&id].ports {
                if let Some(range) = &port.range
                    && used_inputs.contains(port.id.as_str())
                {
                    match self.input(id, &port.id) {
                        Ok(Expression {
                            value: Some(Value::Int(value)),
                            ..
                        }) => {
                            if value < range.min || value > range.max {
                                errors.push(Error::ValueOutOfRange {
                                    node_id: id,
                                    port_id: port.id.clone(),
                                    value,
                                    min: range.min,
                                    max: range.max,
                                });
                            }
                        }
                        Ok(Expression { value: None, .. }) => needs_clamp = true,
                        Ok(_) => errors.push(Error::UnresolvedRange {
                            node_id: id,
                            port_id: port.id.clone(),
                        }),
                        Err(error) => errors.push(error),
                    }
                }
            }
            if let Err(error) = self.prepare_node(id) {
                errors.push(error);
            }
        }
        self.declarations
            .extend(self.helpers.iter().map(|helper| helper.source()));
        if needs_clamp {
            self.declarations.push("static int64_t pulse_clamp_int(int64_t value, int64_t lower, int64_t upper) { return value < lower ? lower : value > upper ? upper : value; }".to_owned());
        }
        errors
    }
    fn prepare_node(&mut self, id: Uuid) -> Result<(), Error> {
        let model = self.lowered[&id].clone();
        for expression in model.expressions() {
            self.used_modules.extend(expression.modules());
        }
        match model {
            LoweredNode::Entry { .. } => {}
            LoweredNode::Expression { output, expression } => {
                let rendered = self.render_expression(id, &expression)?;
                self.helpers.extend(rendered.helpers);
                self.expressions.insert(
                    (id, output),
                    Expression {
                        code: rendered.code,
                        value: rendered.constant.map(core_value),
                    },
                );
            }
            LoweredNode::Branch { condition, .. } => {
                let rendered = self.render_expression(id, &condition)?;
                self.helpers.extend(rendered.helpers);
                self.conditions.insert(id, rendered.code);
            }
            LoweredNode::Statement { body, setup, .. } => {
                for step in setup {
                    let (code, helpers) = self.render_statement(id, &step)?;
                    self.helpers.extend(helpers);
                    if !self.setup.contains(&code) {
                        self.setup.push(code);
                    }
                }
                let mut lines = Vec::new();
                for step in body {
                    let (code, helpers) = self.render_statement(id, &step)?;
                    self.helpers.extend(helpers);
                    lines.push(code);
                }
                self.statements.insert(id, lines.join("\n"));
            }
        }
        Ok(())
    }
    fn render_statement(
        &self,
        id: Uuid,
        step: &Statement,
    ) -> Result<(String, BTreeSet<Helper>), Error> {
        let result = self.render_expression(id, step.expression())?;
        let code = match step {
            Statement::Evaluate(_) => format!("{};", result.code),
            Statement::Capture { output, .. } => {
                format!("{} = {};", self.captured(id, output)?.code, result.code)
            }
            Statement::SetVariable { data_type, .. } => {
                format!("{} = {};", self.variable(id, *data_type)?, result.code)
            }
        };
        Ok((code, result.helpers))
    }
    fn render_expression(
        &self,
        id: Uuid,
        expression: &pulse_codegen::expression::Expression,
    ) -> Result<Rendered, Error> {
        expression
            .render(&mut |reference, data_type| {
                let result = match reference {
                    Reference::Input(port) => self.input(id, port),
                    Reference::Local(port) => self.local_value(id, port),
                    Reference::Output(port) => self.captured(id, port),
                    Reference::Variable => {
                        return self
                            .variable(id, data_type)
                            .map(|code| Rendered {
                                code,
                                constant: None,
                                helpers: BTreeSet::new(),
                            })
                            .map_err(|error| error.to_string());
                    }
                    Reference::Project(ProjectValue::SerialBaudRate) => {
                        return Ok(Rendered::literal(Constant::Integer(i64::from(
                            self.graph.project().resolved_serial_baud_rate(),
                        ))));
                    }
                }
                .map_err(|error| error.to_string())?;
                Ok(Rendered {
                    code: result.code,
                    constant: result.value.and_then(constant),
                    helpers: BTreeSet::new(),
                })
            })
            .map_err(|message| Error::InvalidCodegen {
                node_id: id,
                message,
            })
    }
    fn captured(&self, id: Uuid, port: &str) -> Result<Expression, Error> {
        self.expressions
            .get(&(id, port.to_owned()))
            .cloned()
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: format!("Output {port} has no allocated storage"),
            })
    }
    fn variable(&self, id: Uuid, data_type: Type) -> Result<String, Error> {
        let variable = self
            .graph
            .get_node(id)
            .and_then(|node| node.variable_id())
            .and_then(|id| self.graph.variable(id))
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: "Variable reference is missing".to_owned(),
            })?;
        if pulse_nodes::codegen::port_type(data_type).ok() != Some(variable.data_type().data_type())
        {
            return Err(Error::InvalidCodegen {
                node_id: id,
                message: "Variable reference type mismatch".to_owned(),
            });
        }
        Ok(self.variable_names[&variable.id()].clone())
    }
    pub fn condition(&self, id: Uuid) -> Result<&str, Error> {
        self.conditions
            .get(&id)
            .map(String::as_str)
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: "Branch condition has no generated expression".to_owned(),
            })
    }
    pub fn statement(&self, id: Uuid) -> Result<&str, Error> {
        self.statements
            .get(&id)
            .map(String::as_str)
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: "Node has no generated statements".to_owned(),
            })
    }
    pub fn next(&self, id: Uuid, port: &str) -> Option<Uuid> {
        self.execution.get(&(id, port.to_owned())).copied()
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

fn constant(value: Value) -> Option<Constant> {
    Some(match value {
        Value::Bool(value) => Constant::Boolean(value),
        Value::Int(value) => Constant::Integer(value),
        Value::Float(value) => Constant::Float(value),
        Value::String(value) => Constant::String(value),
        Value::Pin(_) => return None,
    })
}
fn core_value(value: Constant) -> Value {
    match value {
        Constant::Boolean(value) => Value::Bool(value),
        Constant::Integer(value) => Value::Int(value),
        Constant::Float(value) => Value::Float(value),
        Constant::String(value) => Value::String(value),
    }
}
