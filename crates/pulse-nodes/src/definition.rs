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
    pub pin_groups: Vec<crate::pin_groups::PinGroupDefinition>,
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
    pub fn initial_groups(&self) -> pulse_core::pin_group::PinGroups {
        self.pin_groups
            .iter()
            .map(|group| (group.id.clone(), group.initial()))
            .collect()
    }
    pub fn resolve(&self, groups: &pulse_core::pin_group::PinGroups) -> Result<Self, String> {
        let mut resolved = self.clone();
        if groups
            .keys()
            .any(|id| !self.pin_groups.iter().any(|group| group.id == *id))
        {
            return Err("Unknown instance pin group".to_owned());
        }
        let mut ids: std::collections::HashSet<_> =
            self.ports.iter().map(|port| port.id.clone()).collect();
        for group in &self.pin_groups {
            let pins = groups
                .get(&group.id)
                .cloned()
                .unwrap_or_else(|| group.initial());
            for port in group.expand(&pins)? {
                if port.id.trim().is_empty() || !ids.insert(port.id.clone()) {
                    return Err("Invalid or duplicate group port ID".to_owned());
                }
                resolved.ports.push(port);
            }
        }
        Ok(resolved)
    }
    pub fn lower(
        &self,
        groups: &pulse_core::pin_group::PinGroups,
    ) -> Result<pulse_codegen::model::LoweredNode, String> {
        self.lower_with_registry(groups, crate::registry::standard())
    }
    pub fn lower_with_registry(
        &self,
        groups: &pulse_core::pin_group::PinGroups,
        registry: &pulse_codegen::registry::Registry,
    ) -> Result<pulse_codegen::model::LoweredNode, String> {
        let initial;
        let groups = if groups.is_empty() {
            initial = self.initial_groups();
            &initial
        } else {
            groups
        };
        registry.lower(&self.codegen, &crate::pin_groups::identities(groups))
    }
    pub fn instantiate(self, position: NodePosition) -> Result<Node, Error> {
        let groups = self.initial_groups();
        self.instantiate_groups(position, groups)
    }
    pub fn instantiate_groups(
        &self,
        position: NodePosition,
        mut groups: pulse_core::pin_group::PinGroups,
    ) -> Result<Node, Error> {
        for group in &self.pin_groups {
            groups
                .entry(group.id.clone())
                .or_insert_with(|| group.initial());
        }
        let definition = self.resolve(&groups).map_err(Error::InvalidPinGroup)?;
        let mut node = Node::new(&self.id, position)?;
        for definition in definition.ports {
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
        node.set_pin_groups(groups)?;
        Ok(node)
    }
}
