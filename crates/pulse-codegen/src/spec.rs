use crate::{
    expression::{Constant, Expression, ProjectValue, Reference},
    model::Statement,
    module::Type,
    operation::Operation,
    registry::Registry,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallSpec {
    pub module: String,
    pub function: String,
    #[serde(default)]
    pub arguments: Vec<Argument>,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum Argument {
    Port(String),
    Group(GroupSpec),
    Expression(ExpressionSpec),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupSpec {
    pub group: String,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum ExpressionSpec {
    Input(InputSpec),
    Local(LocalSpec),
    Output(OutputSpec),
    Project(ProjectSpec),
    Literal(LiteralSpec),
    Operation(OperationSpec),
    Call(CallExpressionSpec),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSpec {
    pub input: String,
    #[serde(rename = "type")]
    pub data_type: Type,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalSpec {
    pub value: String,
    #[serde(rename = "type")]
    pub data_type: Type,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSpec {
    pub output: String,
    #[serde(rename = "type")]
    pub data_type: Type,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectSpec {
    pub project: ProjectValue,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiteralSpec {
    pub literal: Constant,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationSpec {
    pub operation: Operation,
    pub arguments: Vec<ExpressionSpec>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallExpressionSpec {
    pub call: CallSpec,
}
#[derive(Deserialize)]
#[serde(untagged)]
pub enum StatementSpec {
    Capture(CaptureSpec),
    Evaluate(ExpressionSpec),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureSpec {
    pub capture: String,
    pub expression: ExpressionSpec,
}
impl CallSpec {
    pub fn lower(
        self,
        registry: &Registry,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<Expression, String> {
        let function = registry.function(&self.module, &self.function)?;
        if self.arguments.len() != function.parameters.len() {
            return Err("C++ call argument count does not match its signature".to_owned());
        }
        let arguments = self
            .arguments
            .into_iter()
            .zip(&function.parameters)
            .map(|(argument, parameter)| {
                let expression = match argument {
                    Argument::Port(id)
                        if parameter.data_type != Type::Int64Array && !id.trim().is_empty() =>
                    {
                        Expression::input(id, parameter.data_type)
                    }
                    Argument::Group(group) if parameter.data_type == Type::Int64Array => {
                        let inputs = groups
                            .get(&group.group)
                            .ok_or_else(|| format!("Unknown pin group: {}", group.group))?;
                        if inputs.is_empty() {
                            return Err("C++ array arguments must not be empty".to_owned());
                        }
                        Expression::Int64Array(
                            inputs
                                .iter()
                                .cloned()
                                .map(|id| Expression::input(id, Type::Int64))
                                .collect(),
                        )
                    }
                    Argument::Expression(expression) => expression.lower(registry, groups)?,
                    _ => {
                        return Err(format!(
                            "Invalid C++ argument binding for {}",
                            parameter.name
                        ));
                    }
                };
                if expression.data_type() != parameter.data_type {
                    return Err(format!("C++ argument type mismatch for {}", parameter.name));
                }
                Ok(expression)
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Expression::Call {
            function,
            arguments,
        })
    }
}
impl ExpressionSpec {
    pub fn lower(
        self,
        registry: &Registry,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<Expression, String> {
        Ok(match self {
            Self::Input(spec) => Expression::input(spec.input, spec.data_type),
            Self::Local(spec) => Expression::Reference {
                reference: Reference::Local(spec.value),
                data_type: spec.data_type,
            },
            Self::Output(spec) => Expression::Reference {
                reference: Reference::Output(spec.output),
                data_type: spec.data_type,
            },
            Self::Project(spec) => Expression::Reference {
                reference: Reference::Project(spec.project),
                data_type: Type::Int64,
            },
            Self::Literal(spec) => Expression::Literal(spec.literal),
            Self::Call(spec) => return spec.call.lower(registry, groups),
            Self::Operation(spec) => {
                let arguments = spec
                    .arguments
                    .into_iter()
                    .map(|arg| arg.lower(registry, groups))
                    .collect::<Result<Vec<_>, _>>()?;
                operation(spec.operation, arguments)?
            }
        })
    }
}
pub fn operation(operation: Operation, arguments: Vec<Expression>) -> Result<Expression, String> {
    if arguments.len() != operation.inputs().len()
        || arguments
            .iter()
            .zip(operation.inputs())
            .any(|(arg, expected)| arg.data_type() != *expected)
    {
        return Err("Operation arguments do not match its signature".to_owned());
    }
    Ok(Expression::Operation {
        operation,
        arguments,
    })
}
impl StatementSpec {
    pub fn lower(
        self,
        registry: &Registry,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<Statement, String> {
        Ok(match self {
            Self::Capture(spec) => Statement::Capture {
                output: spec.capture,
                expression: spec.expression.lower(registry, groups)?,
            },
            Self::Evaluate(expression) => Statement::Evaluate(expression.lower(registry, groups)?),
        })
    }
}
