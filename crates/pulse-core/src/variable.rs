use crate::{
    error::Error,
    node::{Node, NodePosition},
    port::{DataType, Port, PortDirection, PortKind},
    value::Value,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariableType {
    Boolean,
    Int,
    Float,
    String,
}

impl VariableType {
    pub fn data_type(self) -> DataType {
        match self {
            Self::Boolean => DataType::Bool,
            Self::Int => DataType::Int,
            Self::Float => DataType::Float,
            Self::String => DataType::String,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Int => "int",
            Self::Float => "float",
            Self::String => "string",
        }
    }
    pub fn default_value(self) -> Value {
        match self {
            Self::Boolean => Value::Bool(false),
            Self::Int => Value::Int(0),
            Self::Float => Value::Float(0.0),
            Self::String => Value::String(String::new()),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VariableStorage {
    #[default]
    Variable,
    Constant,
    Constexpr,
    Macro,
}

impl VariableStorage {
    pub const ALL: [Self; 4] = [Self::Variable, Self::Constant, Self::Constexpr, Self::Macro];

    pub fn supports(self, data_type: VariableType) -> bool {
        self != Self::Constexpr || data_type != VariableType::String
    }

    pub fn allows_set(self) -> bool {
        self == Self::Variable
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariableOperation {
    Get,
    Set,
}

impl VariableOperation {
    pub fn type_id(self, data_type: VariableType) -> String {
        format!(
            "variable.{}.{}",
            if self == Self::Get { "get" } else { "set" },
            data_type.id()
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "VariableData")]
pub struct Variable {
    id: Uuid,
    name: String,
    #[serde(rename = "dataType")]
    data_type: VariableType,
    #[serde(rename = "initialValue")]
    initial_value: Value,
    storage: VariableStorage,
}

impl Variable {
    pub fn new(
        id: Uuid,
        name: String,
        data_type: VariableType,
        initial_value: Value,
    ) -> Result<Self, Error> {
        Self::new_with_storage(
            id,
            name,
            data_type,
            initial_value,
            VariableStorage::default(),
        )
    }

    pub fn new_with_storage(
        id: Uuid,
        name: String,
        data_type: VariableType,
        initial_value: Value,
        storage: VariableStorage,
    ) -> Result<Self, Error> {
        let valid_name = !name.is_empty()
            && name.bytes().enumerate().all(|(i, c)| {
                c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit())
            });
        if !valid_name {
            return Err(Error::InvalidVariable(
                "Use letters, digits and underscores; start with a letter or underscore".to_owned(),
            ));
        }
        if !storage.supports(data_type) {
            return Err(Error::InvalidVariable(
                "Storage kind does not support this data type".to_owned(),
            ));
        }
        if !initial_value.matches(&data_type.data_type()) {
            return Err(Error::InvalidVariable(
                "Initial value does not match variable type".to_owned(),
            ));
        }
        let initial_value = match (data_type, initial_value) {
            (VariableType::Float, Value::Int(value)) => Value::Float(value as f64),
            (_, value) => value,
        };
        Ok(Self {
            id,
            name,
            data_type,
            initial_value,
            storage,
        })
    }
    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn data_type(&self) -> VariableType {
        self.data_type
    }
    pub fn initial_value(&self) -> &Value {
        &self.initial_value
    }
    pub fn storage(&self) -> VariableStorage {
        self.storage
    }
    pub fn allows_operation(&self, operation: VariableOperation) -> bool {
        operation == VariableOperation::Get || self.storage.allows_set()
    }
    pub fn instantiate(
        &self,
        operation: VariableOperation,
        position: NodePosition,
    ) -> Result<Node, Error> {
        if !self.allows_operation(operation) {
            return Err(Error::InvalidVariable(
                "This declaration is read-only".to_owned(),
            ));
        }
        let mut node =
            Node::new(operation.type_id(self.data_type), position)?.with_variable(self.id);
        for port in ports(self.data_type, operation) {
            node.add_port(port)?;
        }
        if operation == VariableOperation::Set {
            node.set_value("value", self.data_type.default_value())?;
        }
        Ok(node)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VariableData {
    id: Uuid,
    name: String,
    data_type: VariableType,
    initial_value: Value,
    #[serde(default)]
    storage: VariableStorage,
}
impl TryFrom<VariableData> for Variable {
    type Error = Error;
    fn try_from(data: VariableData) -> Result<Self, Error> {
        Self::new_with_storage(
            data.id,
            data.name,
            data.data_type,
            data.initial_value,
            data.storage,
        )
    }
}

pub fn parse_type(id: &str) -> Option<(VariableOperation, VariableType)> {
    let id = id.strip_prefix("variable.")?;
    let (operation, data_type) = id.split_once('.')?;
    let operation = match operation {
        "get" => VariableOperation::Get,
        "set" => VariableOperation::Set,
        _ => return None,
    };
    let data_type = match data_type {
        "boolean" => VariableType::Boolean,
        "int" => VariableType::Int,
        "float" => VariableType::Float,
        "string" => VariableType::String,
        _ => return None,
    };
    Some((operation, data_type))
}

pub fn ports(data_type: VariableType, operation: VariableOperation) -> Vec<Port> {
    let data = |direction| {
        Port::new(
            "value",
            PortKind::Data,
            direction,
            Some(data_type.data_type()),
        )
        .expect("valid variable port")
    };
    if operation == VariableOperation::Get {
        vec![data(PortDirection::Output)]
    } else {
        vec![
            Port::new("exec_in", PortKind::Execution, PortDirection::Input, None)
                .expect("valid execution port"),
            data(PortDirection::Input),
            Port::new("exec_out", PortKind::Execution, PortDirection::Output, None)
                .expect("valid execution port"),
        ]
    }
}
