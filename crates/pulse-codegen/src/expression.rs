use crate::{
    module::{Function, Type},
    operation::{Helper, Operation},
};
use serde::Deserialize;
use std::{collections::BTreeSet, fmt::Write};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Constant {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
}
impl Constant {
    pub fn data_type(&self) -> Type {
        match self {
            Self::Boolean(_) => Type::Boolean,
            Self::Integer(_) => Type::Int64,
            Self::Float(_) => Type::Float,
            Self::String(_) => Type::String,
        }
    }
    pub fn code(&self) -> String {
        match self {
            Self::Boolean(value) => value.to_string(),
            Self::Integer(i64::MIN) => "(-9223372036854775807LL - 1LL)".to_owned(),
            Self::Integer(value) => format!("{value}LL"),
            Self::Float(value) => format!("{value:.17e}"),
            Self::String(value) => string_literal(value),
        }
    }
}
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectValue {
    SerialBaudRate,
}
#[derive(Clone, Debug)]
pub enum Reference {
    Input(String),
    Local(String),
    Output(String),
    Variable,
    Project(ProjectValue),
}
#[derive(Clone, Debug)]
pub enum Expression {
    Reference {
        reference: Reference,
        data_type: Type,
    },
    Literal(Constant),
    Int64Array(Vec<Expression>),
    Operation {
        operation: Operation,
        arguments: Vec<Expression>,
    },
    Call {
        function: Function,
        arguments: Vec<Expression>,
    },
}
#[derive(Clone, Debug)]
pub struct Rendered {
    pub code: String,
    pub constant: Option<Constant>,
    pub helpers: BTreeSet<Helper>,
}
impl Rendered {
    pub fn literal(value: Constant) -> Self {
        Self {
            code: value.code(),
            constant: Some(value),
            helpers: BTreeSet::new(),
        }
    }
}
impl Expression {
    pub fn input(id: String, data_type: Type) -> Self {
        Self::Reference {
            reference: Reference::Input(id),
            data_type,
        }
    }
    pub fn data_type(&self) -> Type {
        match self {
            Self::Reference { data_type, .. } => *data_type,
            Self::Literal(value) => value.data_type(),
            Self::Int64Array(_) => Type::Int64Array,
            Self::Operation { operation, .. } => operation.returns(),
            Self::Call { function, .. } => function.returns,
        }
    }
    pub fn references(&self) -> Vec<(&Reference, Type)> {
        match self {
            Self::Reference {
                reference,
                data_type,
            } => vec![(reference, *data_type)],
            Self::Int64Array(arguments)
            | Self::Operation { arguments, .. }
            | Self::Call { arguments, .. } => arguments.iter().flat_map(Self::references).collect(),
            Self::Literal(_) => Vec::new(),
        }
    }
    pub fn is_pure(&self) -> bool {
        match self {
            Self::Call {
                function,
                arguments,
            } => {
                function.effects == crate::module::Effects::Pure
                    && arguments.iter().all(Self::is_pure)
            }
            Self::Operation { arguments, .. } | Self::Int64Array(arguments) => {
                arguments.iter().all(Self::is_pure)
            }
            _ => true,
        }
    }
    pub fn has_io(&self) -> bool {
        match self {
            Self::Call {
                function,
                arguments,
            } => {
                function.effects == crate::module::Effects::Io || arguments.iter().any(Self::has_io)
            }
            Self::Int64Array(arguments) | Self::Operation { arguments, .. } => {
                arguments.iter().any(Self::has_io)
            }
            _ => false,
        }
    }
    pub fn modules(&self) -> BTreeSet<String> {
        let (module, arguments) = match self {
            Self::Call {
                function,
                arguments,
            } => (
                (!function.module.is_empty()).then(|| function.module.clone()),
                arguments,
            ),
            Self::Int64Array(arguments) | Self::Operation { arguments, .. } => (None, arguments),
            _ => return BTreeSet::new(),
        };
        let mut result: BTreeSet<_> = arguments.iter().flat_map(Self::modules).collect();
        result.extend(module);
        result
    }
    pub fn render(
        &self,
        resolve: &mut impl FnMut(&Reference, Type) -> Result<Rendered, String>,
    ) -> Result<Rendered, String> {
        match self {
            Self::Reference {
                reference,
                data_type,
            } => resolve(reference, *data_type),
            Self::Literal(value) => Ok(Rendered::literal(value.clone())),
            Self::Operation {
                operation,
                arguments,
            } => operation.render(
                arguments
                    .iter()
                    .map(|arg| arg.render(resolve))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Self::Call {
                function,
                arguments,
            } => {
                let args = arguments
                    .iter()
                    .map(|arg| arg.render(resolve))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Rendered {
                    code: format!(
                        "{}({})",
                        function.symbol,
                        args.iter()
                            .map(|arg| arg.code.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    constant: None,
                    helpers: args
                        .iter()
                        .flat_map(|arg| arg.helpers.iter().copied())
                        .collect(),
                })
            }
            Self::Int64Array(values) => {
                if values.is_empty() {
                    return Err("C++ array arguments must not be empty".to_owned());
                }
                let values = values
                    .iter()
                    .map(|value| value.render(resolve))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Rendered {
                    code: format!(
                        "pulse::Int64Values<{}>{{{{{}}}}}",
                        values.len(),
                        values
                            .iter()
                            .map(|value| value.code.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    constant: None,
                    helpers: values
                        .iter()
                        .flat_map(|value| value.helpers.iter().copied())
                        .collect(),
                })
            }
        }
    }
}

pub fn string_literal(value: &str) -> String {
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
