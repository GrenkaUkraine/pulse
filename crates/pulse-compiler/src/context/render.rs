use super::{Context, Expression, constant_or_pin, core_value};
use crate::error::Error;
use pulse_codegen::{
    expression::{Constant, ProjectValue, Reference, Rendered},
    model::Statement,
    module::Type,
    operation::Helper,
};
use pulse_core::{graph::RoutineParameter, value::Value};
use std::collections::BTreeSet;
use uuid::Uuid;

impl Context<'_> {
    pub(super) fn render_statement(
        &self,
        id: Uuid,
        step: &Statement,
    ) -> Result<(String, BTreeSet<Helper>), Error> {
        let (result, calls, _) = self.render_expression(id, step.expression())?;
        let code = match step {
            Statement::Evaluate(_) => format!("{};", result.code),
            Statement::Capture { output, .. } => {
                format!("{} = {};", self.captured(id, output)?.code, result.code)
            }
            Statement::CaptureRoutine { .. } => {
                format!("pulse_result_{} = {};", id.simple(), result.code)
            }
            Statement::SetVariable { data_type, .. } => {
                format!("{} = {};", self.variable(id, *data_type)?, result.code)
            }
        };
        let code = if calls.is_empty() {
            code
        } else {
            let declarations = self.call_declarations(&calls);
            format!("{{\n    {declarations}\n    {code}\n}}")
        };
        Ok((code, result.helpers))
    }

    pub fn return_values(&self, id: Uuid, outputs: &[RoutineParameter]) -> Result<String, Error> {
        let mut calls = BTreeSet::new();
        let mut values = Vec::new();
        for output in outputs {
            let value = self.input(id, &output.id.to_string())?;
            calls.extend(value.calls);
            values.push(value.code);
        }
        let mut body = String::new();
        if !calls.is_empty() {
            body.push_str("    ");
            body.push_str(&self.call_declarations(&calls));
            body.push('\n');
        }
        body.push_str(&format!("    return {{{}}};\n", values.join(", ")));
        Ok(self.render_local(&body, "    "))
    }

    pub(super) fn call_declarations(&self, calls: &BTreeSet<Uuid>) -> String {
        // Dependencies must be declared before lambdas that capture them.
        self.order
            .iter()
            .filter(|id| calls.contains(id))
            .map(|id| self.routine_calls[id].as_str())
            .collect::<Vec<_>>()
            .join("\n    ")
    }
    pub(super) fn render_expression(
        &self,
        id: Uuid,
        expression: &pulse_codegen::expression::Expression,
    ) -> Result<(Rendered, BTreeSet<Uuid>, bool), Error> {
        let mut stable = expression.is_pure();
        let mut calls = BTreeSet::new();
        let rendered = expression
            .render(&mut |reference, data_type| {
                let result = match reference {
                    Reference::Input(port) => self.input(id, port),
                    Reference::Local(port) => self.local_value(id, port),
                    Reference::Output(port) => self.captured(id, port),
                    Reference::Variable => {
                        stable = false;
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
                stable &= result.stable;
                calls.extend(result.calls);
                Ok(Rendered {
                    code: result.code,
                    constant: result.value.and_then(|value| constant_or_pin(value).ok()),
                    helpers: BTreeSet::new(),
                })
            })
            .map_err(|message| Error::InvalidCodegen {
                node_id: id,
                message,
            })?;
        Ok((rendered, calls, stable))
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
            expression.code = format!(
                "pulse_clamp_int({}, {}, {})",
                expression.code,
                Constant::Integer(range.min).code(),
                Constant::Integer(range.max).code()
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
        let (code, value) = match constant_or_pin(value.clone()) {
            Ok(constant) => (constant.code(), core_value(constant)),
            Err(id) => {
                let pin = self.board.pin(&id).ok_or_else(|| Error::InvalidPin {
                    node_id,
                    port_id: port_id.to_owned(),
                    pin: id.clone(),
                })?;
                (pin.code.clone(), Value::Pin(id))
            }
        };
        Ok(Expression {
            code,
            value: Some(value),
            calls: BTreeSet::new(),
            stable: true,
        })
    }
}
