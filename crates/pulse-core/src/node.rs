use crate::error::Error;
use crate::non_empty_string::NonEmptyString;
use crate::port::Port;
use crate::value::Value;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "NodeData")]
pub struct Node {
    id: Uuid,
    node_type: NonEmptyString,
    #[serde(default)]
    variable_id: Option<Uuid>,
    position: NodePosition,
    label: Option<NonEmptyString>,
    enabled: bool,
    ports: HashMap<String, Port>,
    #[serde(default)]
    pin_groups: crate::pin_group::PinGroups,
    values: HashMap<String, Value>,
    #[serde(skip)]
    ports_locked: bool,
}

impl Node {
    pub fn new(node_type: impl Into<String>, position: NodePosition) -> Result<Self, Error> {
        let node_type = NonEmptyString::new(node_type, "node type")?;
        position.validate()?;
        Ok(Self {
            id: Uuid::new_v4(),
            node_type,
            variable_id: None,
            position,
            label: None,
            enabled: true,
            ports: HashMap::new(),
            ports_locked: false,
            pin_groups: Default::default(),
            values: HashMap::new(),
        })
    }

    pub fn with_id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn with_variable(mut self, id: Uuid) -> Self {
        self.variable_id = Some(id);
        self
    }

    pub fn variable_id(&self) -> Option<Uuid> {
        self.variable_id
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_ref().map(NonEmptyString::as_str)
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_label(&mut self, label: Option<String>) -> Result<(), Error> {
        self.label = label
            .map(|value| NonEmptyString::new(value, "node label"))
            .transpose()?;
        Ok(())
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn set_position(&mut self, position: NodePosition) -> Result<(), Error> {
        position.validate()?;
        self.position = position;
        Ok(())
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn node_type(&self) -> &str {
        self.node_type.as_str()
    }

    pub fn position(&self) -> &NodePosition {
        &self.position
    }

    pub fn add_port(&mut self, port: Port) -> Result<(), Error> {
        if self.ports_locked {
            return Err(Error::PortsLocked);
        }

        if self.ports.contains_key(port.id()) {
            return Err(Error::DuplicateId(port.id().to_owned()));
        }

        self.ports.insert(port.id().to_string(), port);
        Ok(())
    }

    pub fn get_port(&self, id: &str) -> Option<&Port> {
        self.ports.get(id)
    }

    pub fn port_count(&self) -> usize {
        self.ports.len()
    }

    pub fn ports(&self) -> impl Iterator<Item = &Port> {
        self.ports.values()
    }

    pub fn pin_groups(&self) -> &crate::pin_group::PinGroups {
        &self.pin_groups
    }
    pub fn set_pin_groups(&mut self, groups: crate::pin_group::PinGroups) -> Result<(), Error> {
        if self.ports_locked {
            return Err(Error::PortsLocked);
        }
        let mut ids = std::collections::HashSet::new();
        if groups
            .values()
            .flatten()
            .any(|pin| !self.ports.contains_key(&pin.id) || !ids.insert(&pin.id))
        {
            return Err(Error::InvalidPinGroup(
                "Invalid instance pin groups".to_owned(),
            ));
        }
        self.pin_groups = groups;
        Ok(())
    }
    pub fn values(&self) -> &HashMap<String, Value> {
        &self.values
    }

    pub fn set_value(&mut self, port_id: &str, value: Value) -> Result<(), Error> {
        let port = self.ports.get(port_id).ok_or_else(|| Error::PortNotFound {
            node_id: self.id,
            port_id: port_id.to_owned(),
        })?;
        if !port
            .data_type()
            .is_some_and(|data_type| value.matches(data_type))
        {
            return Err(Error::InvalidPortDataType);
        }
        self.values.insert(port_id.to_owned(), value);
        Ok(())
    }

    pub(crate) fn lock_ports(&mut self) {
        self.ports_locked = true;
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct NodePosition {
    pub x: f32,
    pub y: f32,
}

impl NodePosition {
    pub fn validate(&self) -> Result<(), Error> {
        if self.x.is_finite() && self.y.is_finite() {
            Ok(())
        } else {
            Err(Error::InvalidNodePosition)
        }
    }
}

fn deserialize_ports<'de, D>(deserializer: D) -> Result<HashMap<String, Port>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error as _;

    let ports = HashMap::<String, Port>::deserialize(deserializer)?;
    if ports.iter().any(|(id, port)| id != port.id()) {
        return Err(D::Error::custom("port key must match its ID"));
    }

    Ok(ports)
}

#[derive(Deserialize)]
struct NodeData {
    id: Uuid,
    node_type: NonEmptyString,
    #[serde(default)]
    variable_id: Option<Uuid>,
    position: NodePosition,
    label: Option<NonEmptyString>,
    enabled: bool,
    #[serde(deserialize_with = "deserialize_ports")]
    ports: HashMap<String, Port>,
    #[serde(default)]
    pin_groups: crate::pin_group::PinGroups,
    values: HashMap<String, Value>,
}

impl TryFrom<NodeData> for Node {
    type Error = Error;

    fn try_from(data: NodeData) -> Result<Self, Error> {
        data.position.validate()?;
        let mut node = Self {
            id: data.id,
            node_type: data.node_type,
            variable_id: data.variable_id,
            position: data.position,
            label: data.label,
            enabled: data.enabled,
            ports: data.ports,
            pin_groups: data.pin_groups,
            values: HashMap::new(),
            ports_locked: false,
        };
        node.set_pin_groups(node.pin_groups.clone())?;
        for (id, value) in data.values {
            node.set_value(&id, value)?;
        }
        Ok(node)
    }
}
