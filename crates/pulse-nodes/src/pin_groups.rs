use crate::definition::{ControlKind, DefaultValue, PortDefinition};
use pulse_core::{
    pin_group::{InstancePin, PinGroups},
    port::{DataType, PortDirection, PortKind},
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PinGroupDefinition {
    pub id: String,
    pub direction: String,
    pub data_type: String,
    pub initial_count: usize,
    pub min_count: usize,
    pub max_count: Option<usize>,
    #[serde(default)]
    pub initial_ids: Vec<String>,
    pub title_template: String,
    pub default_value: DefaultValue,
    pub show_control: bool,
}
impl PinGroupDefinition {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty()
            || self.direction != "input"
            || self.data_type != "int"
            || self.min_count == 0
            || self.initial_count < self.min_count
            || self.max_count.is_some_and(|max| max < self.initial_count)
            || !self.default_value.matches(&DataType::Int)
            || (!self.initial_ids.is_empty() && self.initial_ids.len() != self.initial_count)
        {
            return Err(format!("Invalid pin group: {}", self.id));
        }
        Ok(())
    }
    pub fn initial(&self) -> Vec<InstancePin> {
        (0..self.initial_count)
            .map(|index| InstancePin {
                id: self
                    .initial_ids
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| format!("{}_{}", self.id, index + 1)),
                title: None,
            })
            .collect()
    }
    pub fn expand(&self, pins: &[InstancePin]) -> Result<Vec<PortDefinition>, String> {
        if pins.len() < self.min_count || self.max_count.is_some_and(|max| pins.len() > max) {
            return Err(format!("Invalid number of inputs in {}", self.id));
        }
        Ok(pins
            .iter()
            .enumerate()
            .map(|(index, pin)| PortDefinition {
                id: pin.id.clone(),
                title: pin.title.clone().or_else(|| {
                    let title = self
                        .title_template
                        .replace("{index}", &(index + 1).to_string());
                    (!title.is_empty()).then_some(title)
                }),
                kind: PortKind::Data,
                direction: PortDirection::Input,
                data_type: Some(DataType::Int),
                default_value: Some(self.default_value.clone()),
                control: Some(ControlKind::Integer),
                show_control: self.show_control,
                max_connections: Some(1),
                pin_requirements: None,
                range: None,
            })
            .collect())
    }
}
pub fn identities(groups: &PinGroups) -> std::collections::BTreeMap<String, Vec<String>> {
    groups
        .iter()
        .map(|(id, pins)| (id.clone(), pins.iter().map(|pin| pin.id.clone()).collect()))
        .collect()
}
