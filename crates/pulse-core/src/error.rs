use crate::project::PinMode;
use std::fmt;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidVariable(String),
    InvalidRoutine(String),
    InvalidPinGroup(String),
    InvalidProjectFolder(String),
    InvalidNodePosition,
    InvalidWireRoute,
    InvalidCommentBounds,
    CommentNotFound(Uuid),
    ConnectionNotFound(Uuid),
    WirePointNotFound(Uuid),
    VariableNotFound(Uuid),
    DuplicateId(String),
    Empty(String),
    InvalidPortDataType,
    NodeNotFound(Uuid),
    PortNotFound { node_id: Uuid, port_id: String },
    InvalidPortDirection,
    PortKindMismatch,
    DataTypeMismatch,
    SelfConnection,
    DuplicateConnection,
    InputPortAlreadyConnected,
    ExecutionOutputAlreadyConnected,
    PortsLocked,
    InvalidBaudRate,
    UnknownBoard(String),
    InvalidBoardPin(String),
    UndeclaredPin(String),
    UnsupportedPinMode { pin: String, mode: PinMode },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRoutine(message)
            | Self::InvalidVariable(message)
            | Self::InvalidPinGroup(message)
            | Self::InvalidProjectFolder(message) => formatter.write_str(message),
            Self::InvalidNodePosition => {
                formatter.write_str("Node coordinates must be finite numbers")
            }
            Self::InvalidCommentBounds => {
                formatter.write_str("Comment bounds must be finite and positive")
            }
            Self::CommentNotFound(id) => write!(formatter, "comment `{id}` does not exist"),
            Self::InvalidWireRoute => formatter.write_str("invalid wire route"),
            Self::ConnectionNotFound(id) => write!(formatter, "connection `{id}` does not exist"),
            Self::WirePointNotFound(id) => write!(formatter, "wire point `{id}` does not exist"),
            Self::VariableNotFound(id) => write!(formatter, "variable `{id}` does not exist"),
            Self::DuplicateId(id) => write!(formatter, "an item with ID `{id}` already exists"),
            Self::Empty(field) => write!(formatter, "{field} cannot be empty or whitespace-only"),
            Self::InvalidPortDataType => formatter
                .write_str("execution ports cannot have a data type and data ports must have one"),
            Self::NodeNotFound(id) => write!(formatter, "node `{id}` does not exist"),
            Self::PortNotFound { node_id, port_id } => {
                write!(
                    formatter,
                    "port `{port_id}` does not exist on node `{node_id}`"
                )
            }
            Self::InvalidPortDirection => formatter.write_str("ports have invalid directions"),
            Self::PortKindMismatch => formatter.write_str("ports must have the same kind"),
            Self::DataTypeMismatch => formatter.write_str("data port types must match"),
            Self::SelfConnection => formatter.write_str("a node cannot be connected to itself"),
            Self::DuplicateConnection => formatter.write_str("this connection already exists"),
            Self::InputPortAlreadyConnected => {
                formatter.write_str("the input port is already connected")
            }
            Self::ExecutionOutputAlreadyConnected => {
                formatter.write_str("the execution output port is already connected")
            }
            Self::UnknownBoard(id) => write!(formatter, "unknown board {id}"),
            Self::UnsupportedPinMode { pin, mode } => {
                write!(formatter, "pin {pin} does not support mode {mode:?}")
            }
            Self::UndeclaredPin(pin) => {
                write!(formatter, "pin {pin} must be declared in project settings")
            }
            Self::InvalidBoardPin(pin) => write!(formatter, "board pin {pin} does not exist"),
            Self::InvalidBaudRate => {
                formatter.write_str("serial baud rate must be greater than zero")
            }
            Self::PortsLocked => {
                formatter.write_str("node ports cannot be changed after adding the node to a graph")
            }
        }
    }
}

impl std::error::Error for Error {}
