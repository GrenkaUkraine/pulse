use pulse_core::port::PortKind;
use std::fmt;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    DuplicateEntryPoint {
        node_type: String,
        node_ids: Vec<Uuid>,
    },
    UnknownNodeType {
        node_id: Uuid,
        node_type: String,
    },
    DisabledNode(Uuid),
    UnknownBoard(String),
    UnsupportedNode {
        node_id: Uuid,
        board_id: String,
    },
    InvalidPin {
        node_id: Uuid,
        port_id: String,
        pin: String,
    },
    UnresolvedPin {
        node_id: Uuid,
        port_id: String,
    },
    InvalidPort {
        node_id: Uuid,
        port_id: String,
    },
    MissingValue {
        node_id: Uuid,
        port_id: String,
    },
    Cycle {
        node_id: Uuid,
        port_id: Option<String>,
        kind: PortKind,
    },
    ValueBeforeExecution {
        node_id: Uuid,
        port_id: String,
        source_node: Uuid,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateEntryPoint {
                node_type,
                node_ids,
            } => {
                write!(
                    formatter,
                    "multiple `{node_type}` entry points: {node_ids:?}"
                )
            }
            Self::UnknownNodeType { node_id, node_type } => {
                write!(formatter, "unknown type `{node_type}` on node `{node_id}`")
            }
            Self::UnknownBoard(id) => write!(formatter, "unknown board {id}"),
            Self::UnsupportedNode { node_id, board_id } => {
                write!(
                    formatter,
                    "node {node_id} is not supported by board {board_id}"
                )
            }
            Self::InvalidPin {
                node_id,
                port_id,
                pin,
            } => {
                write!(
                    formatter,
                    "pin {pin} is unavailable or incompatible with port {port_id} on node {node_id}"
                )
            }
            Self::UnresolvedPin { node_id, port_id } => {
                write!(
                    formatter,
                    "pin value for port {port_id} on node {node_id} cannot be resolved"
                )
            }
            Self::DisabledNode(node_id) => {
                write!(
                    formatter,
                    "disabled node `{node_id}` is required by the program"
                )
            }
            Self::InvalidPort { node_id, port_id } => {
                write!(
                    formatter,
                    "port `{port_id}` on node `{node_id}` does not match the catalog"
                )
            }
            Self::MissingValue { node_id, port_id } => {
                write!(
                    formatter,
                    "port `{port_id}` on node `{node_id}` has no value"
                )
            }
            Self::Cycle {
                node_id,
                port_id,
                kind,
            } => {
                let kind = match kind {
                    PortKind::Execution => "execution",
                    PortKind::Data => "data",
                };
                write!(formatter, "{kind} cycle at node `{node_id}`")?;
                if let Some(port_id) = port_id {
                    write!(formatter, ", port `{port_id}`")?;
                }
                Ok(())
            }
            Self::ValueBeforeExecution {
                node_id,
                port_id,
                source_node,
            } => {
                write!(
                    formatter,
                    "port `{port_id}` on node `{node_id}` uses a value from node `{source_node}` before its execution is guaranteed"
                )
            }
        }
    }
}

impl std::error::Error for Error {}
