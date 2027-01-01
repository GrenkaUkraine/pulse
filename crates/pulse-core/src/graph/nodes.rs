use super::Graph;
use crate::{
    error::Error,
    node::{Node, NodePosition},
    project::PinMode,
};
use uuid::Uuid;

impl Graph {
    pub fn add_node(&mut self, node: Node) -> Result<(), Error> {
        self.validate_variable_node(&node)?;
        if self.routine_for_event_entry(node.node_type()).is_some()
            && self
                .nodes()
                .any(|existing| existing.node_type() == node.node_type())
        {
            return Err(Error::InvalidRoutine(
                "This event already has a handler on Main Graph".to_owned(),
            ));
        }
        if self.nodes.contains_key(&node.id()) {
            return Err(Error::DuplicateId(node.id().to_string()));
        }

        let node_id = node.id();
        let mut node = node;
        node.lock_ports();
        self.nodes.insert(node_id, node);
        Ok(())
    }

    pub fn replace_node(&mut self, mut node: Node) -> Result<(), Error> {
        if !self.nodes.contains_key(&node.id()) {
            return Err(Error::NodeNotFound(node.id()));
        }
        self.validate_variable_node(&node)?;
        let id = node.id();
        let mut replacement = self.clone();
        node.lock_ports();
        replacement.nodes.insert(id, node);
        replacement.connections.clear();
        replacement.connection_order.clear();
        for edge in self.connections() {
            let node = &replacement.nodes[&id];
            if (edge.from_node() == id && node.get_port(edge.from_port()).is_none())
                || (edge.to_node() == id && node.get_port(edge.to_port()).is_none())
            {
                continue;
            }
            replacement.add_connection(edge.clone())?;
        }
        *self = replacement;
        Ok(())
    }

    pub fn remove_node(&mut self, node_id: Uuid) -> Option<Node> {
        if !self.nodes.contains_key(&node_id) {
            return None;
        }

        self.connections.retain(|_, connection| {
            connection.from_node() != node_id && connection.to_node() != node_id
        });
        self.connection_order
            .retain(|id| self.connections.contains_key(id));
        self.nodes.remove(&node_id)
    }

    pub fn get_node(&self, node_id: Uuid) -> Option<&Node> {
        self.nodes.get(&node_id)
    }

    pub fn set_node_position(
        &mut self,
        node_id: Uuid,
        position: NodePosition,
    ) -> Result<(), Error> {
        self.nodes
            .get_mut(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?
            .set_position(position)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn count_nodes(&self) -> usize {
        self.nodes.len()
    }

    pub fn set_node_label(&mut self, node_id: Uuid, label: Option<String>) -> Result<(), Error> {
        self.nodes
            .get_mut(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?
            .set_label(label)
    }

    pub fn set_node_enabled(&mut self, node_id: Uuid, enabled: bool) -> Result<(), Error> {
        self.nodes
            .get_mut(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?
            .set_enabled(enabled);
        Ok(())
    }

    pub fn set_node_value(
        &mut self,
        node_id: Uuid,
        port_id: &str,
        value: crate::value::Value,
    ) -> Result<(), Error> {
        let node = self
            .nodes
            .get(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?;
        if node.get_port(port_id).and_then(|port| port.data_type())
            == Some(&crate::port::DataType::Pin)
            && let crate::value::Value::Pin(pin) = &value
        {
            let mode = self.project.pin_mode(pin);
            if mode.is_none() || mode == Some(PinMode::Unused) {
                return Err(Error::UndeclaredPin(pin.clone()));
            }
        }
        self.nodes
            .get_mut(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?
            .set_value(port_id, value)
    }
}
