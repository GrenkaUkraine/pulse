use super::Graph;
use crate::{
    connection::Connection, node::Node, non_empty_string::NonEmptyString, project::ProjectSettings,
    variable::Variable,
};
use ::serde::Deserialize;
use std::collections::HashMap;
use uuid::Uuid;

impl<'de> Deserialize<'de> for Graph {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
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

        use ::serde::de::Error as _;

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
