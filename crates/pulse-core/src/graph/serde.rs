use super::{Graph, GraphComment, Routine};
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
            #[serde(default)]
            routines: Vec<Routine>,
            #[serde(default)]
            comments: Vec<GraphComment>,
            nodes: HashMap<Uuid, Node>,
            connections: HashMap<Uuid, Connection>,
            connection_order: Vec<Uuid>,
        }

        let GraphData {
            id,
            name,
            project,
            variables,
            routines,
            comments,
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
            routines: Vec::new(),
            comments: Vec::new(),
            nodes,
            connections: HashMap::with_capacity(connections.len()),
            connection_order: Vec::new(),
        };

        for comment in comments {
            graph.add_comment(comment).map_err(D::Error::custom)?;
        }
        for variable in variables {
            graph.add_variable(variable).map_err(D::Error::custom)?;
        }
        for routine in routines {
            graph.add_routine(routine).map_err(D::Error::custom)?;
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
            graph.add_connection(connection).map_err(D::Error::custom)?;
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
