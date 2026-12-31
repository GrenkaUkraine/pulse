use crate::{builtins, definition::NodeDefinition};
use pulse_core::{
    error::Error,
    node::{Node, NodePosition},
    variable::{VariableStorage, VariableType},
};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug)]
pub enum CatalogError {
    UnknownNodeType(String),
    InvalidFile { path: String, message: String },
    InvalidDefinition(Error),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownNodeType(id) => write!(formatter, "unknown node type: {id}"),
            Self::InvalidFile { path, message } => write!(formatter, "{path}: {message}"),
            Self::InvalidDefinition(error) => write!(formatter, "invalid node definition: {error}"),
        }
    }
}

impl std::error::Error for CatalogError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::UnknownNodeType(_) | Self::InvalidFile { .. } => None,
            Self::InvalidDefinition(error) => Some(error),
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DataTypeMetadata {
    title: String,
    color: String,
    supported_storage: Vec<VariableStorage>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StandardTypes {
    boolean: DataTypeMetadata,
    int: DataTypeMetadata,
    float: DataTypeMetadata,
    string: DataTypeMetadata,
    pin: DataTypeMetadata,
}

impl StandardTypes {
    pub(crate) fn validate_storage(&self) -> bool {
        [
            (&self.boolean, VariableType::Boolean),
            (&self.int, VariableType::Int),
            (&self.float, VariableType::Float),
            (&self.string, VariableType::String),
        ]
        .into_iter()
        .all(|(metadata, data_type)| {
            let supported = VariableStorage::ALL
                .into_iter()
                .filter(|storage| storage.supports(data_type));
            let declared = &metadata.supported_storage;
            declared.len() == supported.clone().count()
                && supported
                    .into_iter()
                    .all(|storage| declared.contains(&storage))
        }) && self.pin.supported_storage.is_empty()
    }
}

pub fn standard_types() -> &'static StandardTypes {
    builtins::standard_types()
}

pub fn definitions() -> impl Iterator<Item = NodeDefinition> {
    builtins::definitions()
}

pub fn find(id: &str) -> Option<NodeDefinition> {
    definitions()
        .find(|definition| definition.id == id)
        .or_else(|| crate::variables::definition(id))
}

pub fn create(id: &str, position: NodePosition) -> Result<Node, CatalogError> {
    find(id)
        .ok_or_else(|| CatalogError::UnknownNodeType(id.to_owned()))?
        .instantiate(position)
        .map_err(CatalogError::InvalidDefinition)
}
