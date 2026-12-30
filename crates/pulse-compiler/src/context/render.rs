use super::{Context, Expression, string_literal};
use crate::error::Error;
use pulse_codegen::{
    expression::{Constant, ProjectValue, Reference, Rendered},
    model::Statement,
    module::Type,
    operation::Helper,
};
use pulse_core::value::Value;
use std::collections::BTreeSet;
use uuid::Uuid;

impl Context<'_> {
    pub(super) fn render_statement(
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
    pub(super) fn render_expression(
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
    pub(super) fn input(&self, node_id: Uuid, port_id: &str) -> Result<Expression, Error> {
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
