use crate::connection::Connection;
use crate::non_empty_string::NonEmptyString;
use crate::project::{PinMode, ProjectSettings};
use crate::variable::{Variable, parse_type};
use crate::{
    error::Error,
    node::{Node, NodePosition},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Graph {
    id: Uuid,
    name: NonEmptyString,
    project: ProjectSettings,
    variables: Vec<Variable>,
    nodes: HashMap<Uuid, Node>,
    connections: HashMap<Uuid, Connection>,
    connection_order: Vec<Uuid>,
}

impl Graph {
    pub fn new(name: impl Into<String>) -> Result<Self, Error> {
        Ok(Self {
            id: Uuid::new_v4(),
            name: NonEmptyString::new(name, "graph name")?,
            project: ProjectSettings::default(),
            variables: Vec::new(),
            nodes: HashMap::new(),
            connections: HashMap::new(),
            connection_order: Vec::new(),
        })
    }

    pub fn with_board(name: impl Into<String>, board_id: &str) -> Result<Self, Error> {
        let mut graph = Self::new(name)?;
        graph.project = ProjectSettings::new(board_id)?;
        Ok(graph)
    }

    pub fn with_id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }
    pub fn variable(&self, id: Uuid) -> Option<&Variable> {
        self.variables.iter().find(|variable| variable.id() == id)
    }
    pub fn add_variable(&mut self, variable: Variable) -> Result<(), Error> {
        if self.variable(variable.id()).is_some() {
            return Err(Error::DuplicateId(variable.id().to_string()));
        }
        if self
            .variables
            .iter()
            .any(|item| item.name() == variable.name())
        {
            return Err(Error::InvalidVariable(
                "A variable with this name already exists".to_owned(),
            ));
        }
        self.variables.push(variable);
        Ok(())
    }
    pub fn update_variable(&mut self, variable: Variable) -> Result<(), Error> {
        let index = self
            .variables
            .iter()
            .position(|item| item.id() == variable.id())
            .ok_or(Error::VariableNotFound(variable.id()))?;
        if self
            .variables
            .iter()
            .any(|item| item.id() != variable.id() && item.name() == variable.name())
        {
            return Err(Error::InvalidVariable(
                "A variable with this name already exists".to_owned(),
            ));
        }
        let changed_type = self.variables[index].data_type() != variable.data_type();
        if changed_type {
            let ids: Vec<_> = self
                .nodes
                .values()
                .filter(|node| node.variable_id() == Some(variable.id()))
                .map(Node::id)
                .collect();
            for id in ids {
                let old = &self.nodes[&id];
                let (operation, _) = parse_type(old.node_type())
                    .ok_or_else(|| Error::InvalidVariable("Invalid variable node".to_owned()))?;
                let mut node = variable
                    .instantiate(operation, old.position().clone())?
                    .with_id(id);
                node.set_label(old.label().map(str::to_owned))?;
                node.set_enabled(old.enabled());
                node.lock_ports();
                self.nodes.insert(id, node);
            }
            let invalid: Vec<_> = self
                .connections
                .values()
                .filter(|connection| {
                    self.nodes[&connection.from_node()]
                        .get_port(connection.from_port())
                        .zip(self.nodes[&connection.to_node()].get_port(connection.to_port()))
                        .is_none_or(|(source, target)| {
                            source.kind() != target.kind()
                                || source.data_type() != target.data_type()
                        })
                })
                .map(Connection::id)
                .collect();
            for id in invalid {
                self.disconnect(id);
            }
        }
        self.variables[index] = variable;
        Ok(())
    }
    pub fn remove_variable(&mut self, id: Uuid) -> Result<(), Error> {
        if self.variable(id).is_none() {
            return Err(Error::VariableNotFound(id));
        }
        let ids: Vec<_> = self
            .nodes
            .values()
            .filter(|node| node.variable_id() == Some(id))
            .map(Node::id)
            .collect();
        for id in ids {
            self.remove_node(id);
        }
        self.variables.retain(|variable| variable.id() != id);
        Ok(())
    }
    fn validate_variable_node(&self, node: &Node) -> Result<(), Error> {
        match (parse_type(node.node_type()), node.variable_id()) {
            (Some((operation, data_type)), Some(id)) => {
                let variable = self.variable(id).ok_or(Error::VariableNotFound(id))?;
                let expected = crate::variable::ports(data_type, operation);
                if variable.data_type() != data_type
                    || node.port_count() != expected.len()
                    || expected
                        .iter()
                        .any(|port| node.get_port(port.id()) != Some(port))
                {
                    return Err(Error::InvalidVariable(
                        "Variable node does not match its variable".to_owned(),
                    ));
                }
                Ok(())
            }
            (None, None) if !node.node_type().starts_with("variable.") => Ok(()),
            _ => Err(Error::InvalidVariable(
                "Invalid variable reference".to_owned(),
            )),
        }
    }
    pub fn add_node(&mut self, node: Node) -> Result<(), Error> {
        self.validate_variable_node(&node)?;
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
            replacement.connect_with_id(
                edge.id(),
                edge.from_node(),
                edge.from_port(),
                edge.to_node(),
                edge.to_port(),
            )?;
        }
        *self = replacement;
        Ok(())
    }
    pub fn project(&self) -> &ProjectSettings {
        &self.project
    }

    pub fn set_project_name(&mut self, name: String) -> Result<(), Error> {
        self.name = NonEmptyString::new(name, "project name")?;
        Ok(())
    }

    pub fn set_serial_baud_rate(&mut self, baud_rate: Option<u32>) -> Result<(), Error> {
        self.project.set_serial_baud_rate(baud_rate)
    }

    pub fn set_pin_name(&mut self, pin: &str, name: String) -> Result<(), Error> {
        self.project.set_pin_name(pin, name)
    }

    pub fn set_pin_mode(&mut self, pin: &str, mode: PinMode) -> Result<(), Error> {
        self.project.set_pin_mode(pin, mode)
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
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
        let node = self
            .nodes
            .get_mut(&node_id)
            .ok_or(Error::NodeNotFound(node_id))?;
        node.set_position(position);
        Ok(())
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn connections(&self) -> impl Iterator<Item = &Connection> {
        self.connection_order
            .iter()
            .filter_map(|id| self.connections.get(id))
    }

    pub fn count_nodes(&self) -> usize {
        self.nodes.len()
    }

    pub fn connect(
        &mut self,
        from_node: Uuid,
        from_port: &str,
        to_node: Uuid,
        to_port: &str,
    ) -> Result<Uuid, Error> {
        self.connect_with_id(Uuid::new_v4(), from_node, from_port, to_node, to_port)
    }

    pub fn connect_with_id(
        &mut self,
        id: Uuid,
        from_node: Uuid,
        from_port: &str,
        to_node: Uuid,
        to_port: &str,
    ) -> Result<Uuid, Error> {
        if self.connections.contains_key(&id) {
            return Err(Error::DuplicateId(id.to_string()));
        }
        self.validate_connection(from_node, from_port, to_node, to_port, true)?;
        let connection = Connection::new_with_id(id, from_node, from_port, to_node, to_port);
        let connection_id = connection.id();
        self.connections.insert(connection_id, connection);
        self.connection_order.push(connection_id);
        Ok(connection_id)
    }

    fn validate_connection(
        &self,
        from_node: Uuid,
        from_port: &str,
        to_node: Uuid,
        to_port: &str,
        check_capacity: bool,
    ) -> Result<(), Error> {
        let source_node = self
            .nodes
            .get(&from_node)
            .ok_or(Error::NodeNotFound(from_node))?;
        let target_node = self
            .nodes
            .get(&to_node)
            .ok_or(Error::NodeNotFound(to_node))?;
        let source_port = source_node
            .get_port(from_port)
            .ok_or_else(|| Error::PortNotFound {
                node_id: from_node,
                port_id: from_port.to_owned(),
            })?;
        let target_port = target_node
            .get_port(to_port)
            .ok_or_else(|| Error::PortNotFound {
                node_id: to_node,
                port_id: to_port.to_owned(),
            })?;

        if source_port.direction() != &crate::port::PortDirection::Output
            || target_port.direction() != &crate::port::PortDirection::Input
        {
            return Err(Error::InvalidPortDirection);
        }
        if source_port.kind() != target_port.kind() {
            return Err(Error::PortKindMismatch);
        }
        if source_port.kind() == &crate::port::PortKind::Data
            && source_port.data_type() != target_port.data_type()
        {
            return Err(Error::DataTypeMismatch);
        }
        if from_node == to_node {
            return Err(Error::SelfConnection);
        }
        if self.connections.values().any(|connection| {
            connection.from_node() == from_node
                && connection.from_port() == from_port
                && connection.to_node() == to_node
                && connection.to_port() == to_port
        }) {
            return Err(Error::DuplicateConnection);
        }
        let incoming = self
            .connections
            .values()
            .filter(|connection| connection.to_node() == to_node && connection.to_port() == to_port)
            .count();
        let outgoing = self
            .connections
            .values()
            .filter(|connection| {
                connection.from_node() == from_node && connection.from_port() == from_port
            })
            .count();
        if target_port
            .max_connections()
            .is_some_and(|limit| limit == 0 || (check_capacity && incoming >= limit))
        {
            return Err(Error::InputPortAlreadyConnected);
        }
        if source_port
            .max_connections()
            .is_some_and(|limit| limit == 0 || (check_capacity && outgoing >= limit))
        {
            return Err(Error::ExecutionOutputAlreadyConnected);
        }
        Ok(())
    }
    pub fn connect_or_replace(
        &mut self,
        from_node: Uuid,
        from_port: &str,
        to_node: Uuid,
        to_port: &str,
    ) -> Result<Uuid, Error> {
        if let Some(connection) = self.connections.values().find(|connection| {
            connection.from_node() == from_node
                && connection.from_port() == from_port
                && connection.to_node() == to_node
                && connection.to_port() == to_port
        }) {
            return Ok(connection.id());
        }
        self.validate_connection(from_node, from_port, to_node, to_port, false)?;
        let input_limit = self.nodes[&to_node]
            .get_port(to_port)
            .unwrap()
            .max_connections();
        let output_limit = self.nodes[&from_node]
            .get_port(from_port)
            .unwrap()
            .max_connections();
        let incoming: Vec<_> = self
            .connection_order
            .iter()
            .copied()
            .filter(|id| {
                let edge = &self.connections[id];
                edge.to_node() == to_node && edge.to_port() == to_port
            })
            .collect();
        let input_remove =
            input_limit.map_or(0, |limit| (incoming.len() + 1).saturating_sub(limit));
        let mut removed: std::collections::HashSet<_> =
            incoming.into_iter().take(input_remove).collect();
        let outgoing: Vec<_> = self
            .connection_order
            .iter()
            .copied()
            .filter(|id| {
                let edge = &self.connections[id];
                !removed.contains(id)
                    && edge.from_node() == from_node
                    && edge.from_port() == from_port
            })
            .collect();
        let output_remove =
            output_limit.map_or(0, |limit| (outgoing.len() + 1).saturating_sub(limit));
        removed.extend(outgoing.into_iter().take(output_remove));
        for id in removed {
            self.disconnect(id);
        }
        self.connect(from_node, from_port, to_node, to_port)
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

    pub fn disconnect(&mut self, connection_id: Uuid) -> Option<Connection> {
        let removed = self.connections.remove(&connection_id);
        self.connection_order.retain(|id| *id != connection_id);
        removed
    }

    pub fn get_connection(&self, connection_id: Uuid) -> Option<&Connection> {
        self.connections.get(&connection_id)
    }

    pub fn connection_count(&self) -> usize {
        self.connections.len()
    }

    pub fn get_node_connections(&self, node_id: Uuid) -> impl Iterator<Item = &Connection> {
        self.connections.values().filter(move |connection| {
            connection.from_node() == node_id || connection.to_node() == node_id
        })
    }
}

impl<'de> Deserialize<'de> for Graph {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct GraphData {
            id: Uuid,
            name: NonEmptyString,
            project: ProjectSettings,
            #[serde(default)]
            variables: Vec<Variable>,
            nodes: HashMap<Uuid, Node>,
            connections: HashMap<Uuid, Connection>,
            connection_order: Vec<Uuid>,
        }

        let GraphData {
            id,
            name,
            project,
            variables,
            mut nodes,
            connections,
            connection_order,
        } = GraphData::deserialize(deserializer)?;

        use serde::de::Error as _;

        project.validate().map_err(D::Error::custom)?;
        for (node_id, node) in &mut nodes {
            if *node_id != node.id() {
                return Err(D::Error::custom("node key must match its ID"));
            }
            node.lock_ports();
        }

        let mut graph = Self {
            id,
            name,
            project,
            variables: Vec::new(),
            nodes,
            connections: HashMap::with_capacity(connections.len()),
            connection_order: Vec::new(),
        };

        for variable in variables {
            graph.add_variable(variable).map_err(D::Error::custom)?;
        }
        for node in graph.nodes.values() {
            graph
                .validate_variable_node(node)
                .map_err(D::Error::custom)?;
        }
        for (connection_id, connection) in connections {
            if connection_id != connection.id() {
                return Err(D::Error::custom("connection key must match its ID"));
            }
            graph
                .validate_connection(
                    connection.from_node(),
                    connection.from_port(),
                    connection.to_node(),
                    connection.to_port(),
                    true,
                )
                .map_err(D::Error::custom)?;
            graph.connections.insert(connection_id, connection);
            graph.connection_order.push(connection_id);
        }

        let ids: std::collections::HashSet<_> = connection_order.iter().collect();
        if ids.len() != connection_order.len()
            || connection_order.len() != graph.connections.len()
            || connection_order
                .iter()
                .any(|id| !graph.connections.contains_key(id))
        {
            return Err(D::Error::custom("invalid connection order"));
        }
        graph.connection_order = connection_order;
        Ok(graph)
    }
}
