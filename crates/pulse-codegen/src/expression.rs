#[derive(Clone, Debug)]
pub enum Expression {
    Input(String),
    Integer(i64),
    Add(Box<Expression>, Box<Expression>),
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
            Self::Add(a, b) => {
                let mut ids = a.input_ids();
                ids.extend(b.input_ids());
                ids
            }
        }
    }
    pub fn render(
        &self,
        input: &mut impl FnMut(&str) -> Result<Rendered, String>,
    ) -> Result<Rendered, String> {
        match self {
            Self::Input(id) => input(id),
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
