use crate::node::NodePosition;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WirePoint {
    pub id: Uuid,
    pub position: NodePosition,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Connection {
    id: Uuid,
    from_node: Uuid,
    from_port: String,
    to_node: Uuid,
    to_port: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) route: Vec<WirePoint>,
}

impl Connection {
    pub(crate) fn new_with_id(
        id: Uuid,
        from_node: Uuid,
        from_port: impl Into<String>,
        to_node: Uuid,
        to_port: impl Into<String>,
    ) -> Self {
        Self {
            id,
            from_node,
            from_port: from_port.into(),
            to_node,
            to_port: to_port.into(),
            route: Vec::new(),
        }
    }

    pub fn route(&self) -> &[WirePoint] {
        &self.route
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn from_node(&self) -> Uuid {
        self.from_node
    }

    pub fn from_port(&self) -> &str {
        &self.from_port
    }

    pub fn to_node(&self) -> Uuid {
        self.to_node
    }

    pub fn to_port(&self) -> &str {
        &self.to_port
    }
}
