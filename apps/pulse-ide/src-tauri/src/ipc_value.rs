use pulse_core::{
    error::Error,
    value::Value,
    variable::{Variable, VariableStorage, VariableType},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub(crate) enum IpcValue {
    Int {
        #[serde(with = "decimal")]
        int: i64,
    },
    Pin {
        pin: String,
    },
    Bool(bool),
    Float(f64),
    String(String),
}

impl From<Value> for IpcValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Int(int) => Self::Int { int },
            Value::Pin(pin) => Self::Pin { pin },
            Value::Bool(value) => Self::Bool(value),
            Value::Float(value) => Self::Float(value),
            Value::String(value) => Self::String(value),
        }
    }
}

impl From<IpcValue> for Value {
    fn from(value: IpcValue) -> Self {
        match value {
            IpcValue::Int { int } => Self::Int(int),
            IpcValue::Pin { pin } => Self::Pin(pin),
            IpcValue::Bool(value) => Self::Bool(value),
            IpcValue::Float(value) => Self::Float(value),
            IpcValue::String(value) => Self::String(value),
        }
    }
}

mod decimal {
    use serde::{Deserialize, Deserializer, Serializer, de::Error as _};

    pub fn serialize<S: Serializer>(value: &i64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(value)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct IpcVariable {
    id: Uuid,
    name: String,
    data_type: VariableType,
    initial_value: IpcValue,
    storage: VariableStorage,
}

impl From<&Variable> for IpcVariable {
    fn from(variable: &Variable) -> Self {
        Self {
            id: variable.id(),
            name: variable.name().to_owned(),
            data_type: variable.data_type(),
            initial_value: variable.initial_value().clone().into(),
            storage: variable.storage(),
        }
    }
}

impl TryFrom<IpcVariable> for Variable {
    type Error = Error;

    fn try_from(value: IpcVariable) -> Result<Self, Error> {
        Self::new_with_storage(
            value.id,
            value.name,
            value.data_type,
            value.initial_value.into(),
            value.storage,
        )
    }
}
