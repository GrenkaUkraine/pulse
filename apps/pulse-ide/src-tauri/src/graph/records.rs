use pulse_core::{
    connection::Connection,
    graph::Graph,
    node::{Node, NodePosition},
    value::Value,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct NodeInstance<V = Value> {
    pub(crate) id: Uuid,
    pub(crate) type_id: String,
    #[serde(default)]
    pub(crate) variable_id: Option<Uuid>,
    #[serde(default)]
    pub(crate) pin_groups: pulse_core::pin_group::PinGroups,
    pub(crate) label: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) position: NodePosition,
    pub(crate) values: HashMap<String, V>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GraphConnection {
    pub(crate) id: Uuid,
    pub(crate) source: Uuid,
    pub(crate) source_handle: String,
    pub(crate) target: Uuid,
    pub(crate) target_handle: String,
}

impl<V: From<Value>> NodeInstance<V> {
    pub(crate) fn from_graph(graph: &Graph) -> Vec<Self> {
        let mut nodes: Vec<_> = graph.nodes().map(Self::from).collect();
        nodes.sort_by_key(|node| node.id);
        nodes
    }
}

impl<V: From<Value>> From<&Node> for NodeInstance<V> {
    fn from(node: &Node) -> Self {
        Self {
            id: node.id(),
            type_id: node.node_type().to_owned(),
            variable_id: node.variable_id(),
            pin_groups: node.pin_groups().clone(),
            label: node.label().map(str::to_owned),
            enabled: node.enabled(),
            position: node.position().clone(),
            values: node
                .values()
                .iter()
                .map(|(id, value)| (id.clone(), value.clone().into()))
                .collect(),
        }
    }
}

impl GraphConnection {
    pub(crate) fn from_graph(graph: &Graph) -> Vec<Self> {
        graph.connections().map(Self::from).collect()
    }
}

impl From<&Connection> for GraphConnection {
    fn from(edge: &Connection) -> Self {
        Self {
            id: edge.id(),
            source: edge.from_node(),
            source_handle: edge.from_port().to_owned(),
            target: edge.to_node(),
            target_handle: edge.to_port().to_owned(),
        }
    }
}
