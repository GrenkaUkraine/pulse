use super::Graph;
use crate::{
    connection::{Connection, WirePoint},
    error::Error,
};
use std::collections::HashSet;
use uuid::Uuid;

impl Graph {
    pub fn connections(&self) -> impl Iterator<Item = &Connection> {
        self.connection_order
            .iter()
            .filter_map(|id| self.connections.get(id))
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
        self.add_connection(Connection::new_with_id(
            id, from_node, from_port, to_node, to_port,
        ))
    }

    pub fn connect_with_route(
        &mut self,
        id: Uuid,
        from_node: Uuid,
        from_port: &str,
        to_node: Uuid,
        to_port: &str,
        route: Vec<WirePoint>,
    ) -> Result<Uuid, Error> {
        let mut connection = Connection::new_with_id(id, from_node, from_port, to_node, to_port);
        connection.route = route;
        self.add_connection(connection)
    }

    pub(super) fn add_connection(&mut self, connection: Connection) -> Result<Uuid, Error> {
        let id = connection.id();
        if self.connections.contains_key(&id) {
            return Err(Error::DuplicateId(id.to_string()));
        }
        self.validate_connection(
            connection.from_node(),
            connection.from_port(),
            connection.to_node(),
            connection.to_port(),
            true,
        )?;
        self.validate_wire_route(&connection)?;
        self.connections.insert(id, connection);
        self.connection_order.push(id);
        Ok(id)
    }

    fn validate_wire_route(&self, connection: &Connection) -> Result<(), Error> {
        let mut seen = HashSet::new();
        let route = connection.route();
        for (index, point) in route.iter().enumerate() {
            point.position.validate()?;
            if !seen.insert(point.id) {
                return Err(Error::InvalidWireRoute);
            }
            for edge in self.connections() {
                if let Some(other_index) =
                    edge.route().iter().position(|other| other.id == point.id)
                    && (edge.from_node() != connection.from_node()
                        || edge.from_port() != connection.from_port()
                        || edge.route()[..=other_index] != route[..=index])
                {
                    return Err(Error::InvalidWireRoute);
                }
            }
        }
        Ok(())
    }

    pub(super) fn validate_connection(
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
