#[derive(Clone, Debug)]
pub enum Expression {
    Input(String),
    Integer(i64),
    Int64Array(Vec<Expression>),
    Add(Box<Expression>, Box<Expression>),
    Call {
        function: crate::module::Function,
        arguments: Vec<Expression>,
    },
}
#[derive(Clone, Debug)]
pub struct Rendered {
    pub code: String,
    pub constant: Option<i64>,
    pub needs_add_helper: bool,
}
pub const ADD_HELPER: &str = "static int64_t pulse_add_int(int64_t a, int64_t b) { const uint64_t result = static_cast<uint64_t>(a) + static_cast<uint64_t>(b); return result <= static_cast<uint64_t>(INT64_MAX) ? static_cast<int64_t>(result) : -1 - static_cast<int64_t>(UINT64_MAX - result); }";
impl Expression {
    pub fn input_ids(&self) -> Vec<&str> {
        match self {
            Self::Input(id) => vec![id],
            Self::Integer(_) => Vec::new(),
            Self::Int64Array(values) => values.iter().flat_map(Self::input_ids).collect(),
            Self::Call { arguments, .. } => arguments.iter().flat_map(Self::input_ids).collect(),
            Self::Add(a, b) => {
                let mut ids = a.input_ids();
                ids.extend(b.input_ids());
                ids
            }
        }
    }
    pub fn data_type(&self) -> crate::module::Type {
        match self {
            Self::Call { function, .. } => function.returns,
            Self::Int64Array(_) => crate::module::Type::Int64Array,
            _ => crate::module::Type::Int64,
        }
    }
    pub fn typed_inputs(&self) -> Vec<(&str, crate::module::Type)> {
        match self {
            Self::Call {
                function,
                arguments,
            } => arguments
                .iter()
                .zip(&function.parameters)
                .flat_map(|(argument, param)| {
                    argument.input_ids().into_iter().map(|id| {
                        (
                            id,
                            if param.data_type == crate::module::Type::Int64Array {
                                crate::module::Type::Int64
                            } else {
                                param.data_type
                            },
                        )
                    })
                })
                .collect(),
            _ => self
                .input_ids()
                .into_iter()
                .map(|id| (id, crate::module::Type::Int64))
                .collect(),
        }
    }
    pub fn modules(&self) -> std::collections::BTreeSet<String> {
        match self {
            Self::Call {
                function,
                arguments,
            } => {
                let mut result = std::collections::BTreeSet::from([function.module.clone()]);
                for arg in arguments {
                    result.extend(arg.modules());
                }
                result
            }
            Self::Int64Array(values) => values.iter().flat_map(Self::modules).collect(),
            Self::Add(a, b) => {
                let mut result = a.modules();
                result.extend(b.modules());
                result
            }
            _ => Default::default(),
        }
    }
    pub fn render(
        &self,
        input: &mut impl FnMut(&str) -> Result<Rendered, String>,
    ) -> Result<Rendered, String> {
        match self {
            Self::Input(id) => input(id),
            Self::Int64Array(values) => {
                if values.is_empty() {
                    return Err("C++ array arguments must not be empty".to_owned());
                }
                let values = values
                    .iter()
                    .map(|value| value.render(input))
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
                    needs_add_helper: values.iter().any(|value| value.needs_add_helper),
                })
            }
            Self::Call {
                function,
                arguments,
            } => {
                let args = arguments
                    .iter()
                    .map(|arg| arg.render(input))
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
                    needs_add_helper: args.iter().any(|arg| arg.needs_add_helper),
                })
            }
            Self::Integer(value) => Ok(Rendered {
                code: if *value == i64::MIN {
                    "(-9223372036854775807LL - 1LL)".to_owned()
                } else {
                    format!("{value}LL")
                },
                constant: Some(*value),
                needs_add_helper: false,
            }),
            Self::Add(a, b) => {
                let a = a.render(input)?;
                let b = b.render(input)?;
                if let (Some(a), Some(b)) = (a.constant, b.constant) {
                    return Self::Integer(a.wrapping_add(b)).render(input);
                }
                if a.constant == Some(0) {
                    return Ok(b);
                }
                if b.constant == Some(0) {
                    return Ok(a);
                }
                Ok(Rendered {
                    code: format!("pulse_add_int({}, {})", a.code, b.code),
                    constant: None,
                    needs_add_helper: true,
                })
            }
        }
    }
}
