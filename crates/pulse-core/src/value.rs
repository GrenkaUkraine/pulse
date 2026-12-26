use crate::port::DataType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    #[serde(with = "pin")]
    Pin(String),
}

impl Value {
    pub fn matches(&self, data_type: &DataType) -> bool {
        match (self, data_type) {
            (Self::Bool(_), DataType::Bool)
            | (Self::Int(_), DataType::Int)
            | (Self::String(_), DataType::String) => true,
            (Self::Pin(id), DataType::Pin) => !id.trim().is_empty(),
            (Self::Float(value), DataType::Float) => value.is_finite(),
            (Self::Int(_), DataType::Float) => true,
            _ => false,
        }
    }
}

mod pin {
    use serde::{Deserialize, Deserializer, Serializer, ser::SerializeStruct};

    pub fn serialize<S>(pin: &str, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut value = serializer.serialize_struct("Pin", 1)?;
        value.serialize_field("pin", pin)?;
        value.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<String, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Pin {
            pin: String,
        }
        Ok(Pin::deserialize(deserializer)?.pin)
    }
}
