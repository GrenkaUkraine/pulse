use pulse_compiler::{diagnostics::Diagnostic as Scoped, error::Error};
use pulse_core::graph::Graph;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Diagnostic {
    graph_id: Uuid,
    code: &'static str,
    message: String,
    node_ids: Vec<Uuid>,
    port_id: Option<String>,
}

impl Diagnostic {
    fn new(
        graph_id: Uuid,
        code: &'static str,
        message: impl Into<String>,
        node_ids: Vec<Uuid>,
        port_id: Option<String>,
    ) -> Self {
        Self {
            graph_id,
            code,
            message: message.into(),
            node_ids,
            port_id,
        }
    }
}

pub(crate) fn collect(graph: &Graph) -> Vec<Diagnostic> {
    pulse_compiler::diagnostics::check_scoped(graph)
        .into_iter()
        .map(|Scoped { graph_id, error }| match error {
            Error::DuplicateEntryPoint {
                node_type,
                node_ids,
            } => {
                let title = match node_type.as_str() {
                    "setup" => "On Setup",
                    "loop" => "On Loop",
                    _ => "On Event",
                };
                Diagnostic::new(
                    graph_id,
                    "duplicateEntryPoint",
                    format!("Only one {title} entry is allowed."),
                    node_ids,
                    None,
                )
            }
            Error::UnknownNodeType { node_id, node_type } => Diagnostic::new(
                graph_id,
                "unknownNodeType",
                format!("Node type {node_type} is not available in the catalog."),
                vec![node_id],
                None,
            ),
            Error::DisabledNode(node_id) => Diagnostic::new(
                graph_id,
                "disabledNode",
                "A disabled node is required by the execution flow.",
                vec![node_id],
                None,
            ),
            Error::UnknownBoard(board) => Diagnostic::new(
                graph_id,
                "unknownBoard",
                format!("Board {board} is not available."),
                vec![],
                None,
            ),
            Error::UnsupportedBackend(backend) => Diagnostic::new(
                graph_id,
                "unsupportedBackend",
                format!("Code generation for {backend} is not supported."),
                vec![],
                None,
            ),
            Error::UnsupportedDataType {
                node_id,
                port_id,
                data_type,
            } => Diagnostic::new(
                graph_id,
                "unsupportedDataType",
                format!("Code generation for {data_type:?} values is not supported."),
                vec![node_id],
                Some(port_id),
            ),
            Error::InvalidCodegen { node_id, message } => {
                Diagnostic::new(graph_id, "invalidCodegen", message, vec![node_id], None)
            }
            Error::MultipleConnections { node_id, port_id } => Diagnostic::new(
                graph_id,
                "multipleConnections",
                "Only one connection is supported for this port.",
                vec![node_id],
                Some(port_id),
            ),
            Error::UnresolvedRange { node_id, port_id } => Diagnostic::new(
                graph_id,
                "unresolvedRange",
                "A constant value is required to check this input's range.",
                vec![node_id],
                Some(port_id),
            ),
            Error::ValueOutOfRange {
                node_id,
                port_id,
                value,
                min,
                max,
            } => Diagnostic::new(
                graph_id,
                "valueOutOfRange",
                format!("Value {value} must be between {min} and {max}."),
                vec![node_id],
                Some(port_id),
            ),
            Error::UnsupportedNode { node_id, board_id } => Diagnostic::new(
                graph_id,
                "unsupportedNode",
                format!("This node is not supported by board {board_id}."),
                vec![node_id],
                None,
            ),
            Error::InvalidPin {
                node_id,
                port_id,
                pin,
            } => Diagnostic::new(
                graph_id,
                "invalidPin",
                format!("GPIO {pin} is not declared or does not support this input."),
                vec![node_id],
                Some(port_id),
            ),
            Error::UnresolvedPin { node_id, port_id } => Diagnostic::new(
                graph_id,
                "unresolvedPin",
                "Select a declared GPIO or connect a constant pin value.",
                vec![node_id],
                Some(port_id),
            ),
            Error::InvalidPort { node_id, port_id } => Diagnostic::new(
                graph_id,
                "invalidPort",
                "This port does not match the node definition.",
                vec![node_id],
                Some(port_id),
            ),
            Error::MissingValue { node_id, port_id } => Diagnostic::new(
                graph_id,
                "missingValue",
                "A required value is missing. Connect an input or enter a local value.",
                vec![node_id],
                Some(port_id),
            ),
            Error::Cycle {
                node_id,
                port_id,
                kind,
            } => Diagnostic::new(
                graph_id,
                "cycle",
                format!("{kind:?} flow contains a cycle."),
                vec![node_id],
                port_id,
            ),
            Error::ValueBeforeExecution {
                node_id,
                port_id,
                source_node,
            } => Diagnostic::new(
                graph_id,
                "valueBeforeExecution",
                "This value is used before its source node is guaranteed to execute.",
                vec![node_id, source_node],
                Some(port_id),
            ),
        })
        .collect()
}
