use crate::{codegen::Codegen, requirements::NodeRequirements};
use pulse_core::{
    board::PinRequirements,
    error::Error,
    node::{Node, NodePosition},
    port::{DataType, Port, PortDirection, PortKind},
};
use serde::{Deserialize, Serialize};

pub use pulse_core::value::Value as DefaultValue;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeKind {
    Event,
    Action,
    Flow,
    Value,
    Logic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ControlKind {
    Checkbox,
    Integer,
    Decimal,
    Text,
    Pin,
}

#[derive(Clone, Debug)]
pub struct PortDefinition {
    pub id: String,
    pub title: Option<String>,
    pub kind: PortKind,
    pub direction: PortDirection,
    pub data_type: Option<DataType>,
    pub default_value: Option<DefaultValue>,
    pub control: Option<ControlKind>,
    pub show_control: bool,
    pub max_connections: Option<usize>,
    pub pin_requirements: Option<PinRequirements>,
    pub range: Option<IntegerRange>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntegerRange {
    pub min: i64,
    pub max: i64,
}

#[derive(Clone, Debug)]
pub struct NodeDefinition {
    pub category: NodeCategory,
    pub kind: NodeKind,
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub icon: String,
    pub ports: Vec<PortDefinition>,
    pub requirements: Option<NodeRequirements>,
    pub codegen: Codegen,
    pub order: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeCategory {
    pub id: String,
    pub title: String,
}

impl NodeCategory {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn display_name(&self) -> &str {
        &self.title
    }
}

impl NodeDefinition {
    pub fn instantiate(self, position: NodePosition) -> Result<Node, Error> {
        let mut node = Node::new(self.id, position)?;
        for definition in self.ports {
            let port = Port::new(
                &definition.id,
                definition.kind,
                definition.direction,
                definition.data_type,
            )?
            .with_connection_limit(definition.max_connections);
            node.add_port(port)?;
            if let Some(value) = definition.default_value {
                node.set_value(&definition.id, value)?;
            }
        }
        Ok(node)
    }
}
