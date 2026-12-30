use super::{Context, Expression};
use crate::error::Error;
use pulse_codegen::{
    expression::{Constant, Reference},
    model::LoweredNode,
};
use pulse_core::value::Value;
use std::collections::BTreeSet;
use uuid::Uuid;

impl Context<'_> {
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
}

fn core_value(value: Constant) -> Value {
    match value {
        Constant::Boolean(value) => Value::Bool(value),
        Constant::Integer(value) => Value::Int(value),
        Constant::Float(value) => Value::Float(value),
        Constant::String(value) => Value::String(value),
    }
}
