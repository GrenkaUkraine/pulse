use crate::{
    expression::{Constant, Rendered},
    module::Type,
};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Not,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Helper {
    Add,
    Subtract,
    Multiply,
}
impl Helper {
    pub fn name(self) -> &'static str {
        match self {
            Self::Add => "pulse_add_int",
            Self::Subtract => "pulse_subtract_int",
            Self::Multiply => "pulse_multiply_int",
        }
    }
    pub fn source(self) -> String {
        let symbol = match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
        };
        format!(
            "static int64_t {}(int64_t a, int64_t b) {{ const uint64_t result = static_cast<uint64_t>(a) {symbol} static_cast<uint64_t>(b); return result <= static_cast<uint64_t>(INT64_MAX) ? static_cast<int64_t>(result) : -1 - static_cast<int64_t>(UINT64_MAX - result); }}",
            self.name()
        )
    }
}
impl Operation {
    pub fn inputs(self) -> &'static [Type] {
        match self {
            Self::Not => &[Type::Boolean],
            _ => &[Type::Int64, Type::Int64],
        }
    }
    pub fn returns(self) -> Type {
        match self {
            Self::Add | Self::Subtract | Self::Multiply => Type::Int64,
            _ => Type::Boolean,
        }
    }
    pub fn render(self, args: Vec<Rendered>) -> Result<Rendered, String> {
        if args.len() != self.inputs().len() {
            return Err("Invalid operation argument count".to_owned());
        }
        let helpers: BTreeSet<_> = args
            .iter()
            .flat_map(|arg| arg.helpers.iter().copied())
            .collect();
        if let Self::Not = self {
            return Ok(match &args[0].constant {
                Some(Constant::Boolean(value)) => Rendered::literal(Constant::Boolean(!value)),
                _ => Rendered {
                    code: format!("(!{})", args[0].code),
                    constant: None,
                    helpers,
                },
            });
        }
        let (a, b) = (&args[0], &args[1]);
        if let (Some(Constant::Integer(a)), Some(Constant::Integer(b))) = (&a.constant, &b.constant)
        {
            let value = match self {
                Self::Add => Constant::Integer(a.wrapping_add(*b)),
                Self::Subtract => Constant::Integer(a.wrapping_sub(*b)),
                Self::Multiply => Constant::Integer(a.wrapping_mul(*b)),
                Self::Equal => Constant::Boolean(a == b),
                Self::NotEqual => Constant::Boolean(a != b),
                Self::Less => Constant::Boolean(a < b),
                Self::LessEqual => Constant::Boolean(a <= b),
                Self::Greater => Constant::Boolean(a > b),
                Self::GreaterEqual => Constant::Boolean(a >= b),
                Self::Not => unreachable!(),
            };
            return Ok(Rendered::literal(value));
        }
        if matches!(self, Self::Add) {
            if a.constant == Some(Constant::Integer(0)) {
                return Ok(b.clone());
            }
            if b.constant == Some(Constant::Integer(0)) {
                return Ok(a.clone());
            }
        }
        let helper = match self {
            Self::Add => Some(Helper::Add),
            Self::Subtract => Some(Helper::Subtract),
            Self::Multiply => Some(Helper::Multiply),
            _ => None,
        };
        let mut helpers = helpers;
        let code = if let Some(helper) = helper {
            helpers.insert(helper);
            format!("{}({}, {})", helper.name(), a.code, b.code)
        } else {
            let symbol = match self {
                Self::Equal => "==",
                Self::NotEqual => "!=",
                Self::Less => "<",
                Self::LessEqual => "<=",
                Self::Greater => ">",
                Self::GreaterEqual => ">=",
                _ => unreachable!(),
            };
            format!("({} {symbol} {})", a.code, b.code)
        };
        Ok(Rendered {
            code,
            constant: None,
            helpers,
        })
    }
}
