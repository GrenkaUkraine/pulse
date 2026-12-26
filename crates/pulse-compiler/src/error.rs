use pulse_core::port::{DataType, PortKind};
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
    UnsupportedBackend(String),
    UnsupportedDataType {
        node_id: Uuid,
        port_id: String,
        data_type: DataType,
    },
    InvalidCodegen {
        node_id: Uuid,
        message: String,
    },
    InvalidTemplate {
        node_id: Uuid,
        path: String,
        message: String,
    },
    MultipleConnections {
        node_id: Uuid,
        port_id: String,
    },
    UnresolvedRange {
        node_id: Uuid,
        port_id: String,
    },
    ValueOutOfRange {
        node_id: Uuid,
        port_id: String,
        value: i64,
        min: i64,
        max: i64,
    },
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
            Self::UnsupportedBackend(backend) => {
                write!(formatter, "unsupported code generation backend: {backend}")
            }
            Self::UnsupportedDataType {
                node_id,
                port_id,
                data_type,
            } => {
                write!(
                    formatter,
                    "type {data_type:?} on port {port_id} of node {node_id} is not supported by the generator"
                )
            }
            Self::InvalidCodegen { node_id, message } => {
                write!(formatter, "node {node_id}: {message}")
            }
            Self::InvalidTemplate {
                node_id,
                path,
                message,
            } => write!(formatter, "node {node_id}, template {path}: {message}"),
            Self::MultipleConnections { node_id, port_id } => {
                write!(
                    formatter,
                    "port {port_id} on node {node_id} requires a single connection for code generation"
                )
            }
            Self::UnresolvedRange { node_id, port_id } => {
                write!(
                    formatter,
                    "range of port {port_id} on node {node_id} cannot be checked for a non-constant value"
                )
            }
            Self::ValueOutOfRange {
                node_id,
                port_id,
                value,
                min,
                max,
            } => {
                write!(
                    formatter,
                    "value {value} on port {port_id} of node {node_id} must be between {min} and {max}"
                )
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
