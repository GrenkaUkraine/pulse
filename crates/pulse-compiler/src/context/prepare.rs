use super::{Context, Expression, core_value};
use crate::error::Error;
use pulse_codegen::{
    expression::{Expression as ModelExpression, Reference},
    model::LoweredNode,
    module::Type,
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
            LoweredNode::Boundary | LoweredNode::Entry { .. } => {}
            LoweredNode::Emit { call } => {
                let (code, helpers) =
                    self.render_statement(id, &pulse_codegen::model::Statement::Evaluate(call))?;
                self.helpers.extend(helpers);
                self.statements.insert(id, format!("{code}\nreturn;"));
            }
            LoweredNode::Return { values } => {
                let mut calls = BTreeSet::new();
                let mut results = Vec::new();
                for value in values {
                    let (rendered, dependencies, _) = self.render_expression(id, &value)?;
                    self.helpers.extend(rendered.helpers);
                    calls.extend(dependencies);
                    results.push(rendered.code);
                }
                let mut code = self.call_declarations(&calls);
                if !code.is_empty() {
                    code.push('\n');
                }
                if results.is_empty() {
                    code.push_str("return;");
                } else {
                    code.push_str(&format!("return {{{}}};", results.join(", ")));
                }
                self.statements.insert(id, code);
            }
            LoweredNode::Expression { output, expression } => {
                let (rendered, calls, stable) = self.render_expression(id, &expression)?;
                self.helpers.extend(rendered.helpers);
                let ty = expression.data_type();
                let value = rendered.constant.map(core_value);
                let code = if stable
                    && calls.is_empty()
                    && value.is_none()
                    && matches!(ty, Type::Int64 | Type::Float | Type::Boolean | Type::String)
                    && matches!(
                        expression,
                        ModelExpression::Call { .. } | ModelExpression::Operation { .. }
                    ) {
                    self.remember_expression(rendered.code, ty.cpp())
                } else {
                    rendered.code
                };
                self.expressions.insert(
                    (id, output),
                    Expression {
                        code,
                        value,
                        calls,
                        stable,
                    },
                );
            }
            LoweredNode::RoutineCall {
                symbol,
                arguments,
                fields,
            } => {
                let mut calls = BTreeSet::from([id]);
                let mut values = Vec::new();
                for argument in arguments {
                    let (rendered, dependencies, _) = self.render_expression(id, &argument)?;
                    self.helpers.extend(rendered.helpers);
                    calls.extend(dependencies);
                    values.push(rendered.code);
                }
                let name = format!("pulse_call_{}", id.simple());
                self.routine_calls.insert(
                    id,
                    format!(
                        "auto {name} = pulse_memoize([&]() {{ return {symbol}({}); }});",
                        values.join(", ")
                    ),
                );
                for (port, member) in fields {
                    self.expressions.insert(
                        (id, port),
                        Expression {
                            code: format!("{name}.get().{member}"),
                            value: None,
                            calls: calls.clone(),
                            stable: false,
                        },
                    );
                }
            }
            LoweredNode::Branch { condition, .. } => {
                let (rendered, calls, _) = self.render_expression(id, &condition)?;
                self.helpers.extend(rendered.helpers);
                let condition = if calls.is_empty() {
                    rendered.code
                } else {
                    let declarations = self.call_declarations(&calls);
                    format!(
                        "[&]() {{\n    {declarations}\n    return {};\n}}()",
                        rendered.code
                    )
                };
                self.conditions.insert(id, condition);
            }
            LoweredNode::Statement { body, setup, .. } => {
                for step in setup {
                    let (code, helpers) = self.render_statement(id, &step)?;
                    self.helpers.extend(helpers);
                    let (declarations, code) = self.reuse_scope([code.as_str()]).render(&code);
                    let code = if declarations.is_empty() {
                        code
                    } else {
                        format!("{{\n    {}\n    {code}\n}}", declarations.join("\n    "))
                    };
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
