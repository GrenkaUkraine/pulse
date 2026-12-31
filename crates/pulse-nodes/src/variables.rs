use crate::definition::{ControlKind, NodeCategory, NodeDefinition, NodeKind, PortDefinition};
use pulse_core::{
    port::PortKind,
    variable::{VariableOperation, VariableType, parse_type, ports},
};

pub fn definition(id: &str) -> Option<NodeDefinition> {
    let (operation, data_type) = parse_type(id)?;
    let get = operation == VariableOperation::Get;
    Some(NodeDefinition {
        id: id.to_owned(),
        category: NodeCategory {
            id: "variables".to_owned(),
            title: "Variables".to_owned(),
        },
        display_name: if get { "Get Variable" } else { "Set Variable" }.to_owned(),
        description: if get {
            "Read the current variable value"
        } else {
            "Set the variable value"
        }
        .to_owned(),
        kind: if get {
            NodeKind::Value
        } else {
            NodeKind::Action
        },
        icon: "variable".to_owned(),
        requirements: None,
        order: 0,
        pin_groups: Vec::new(),
        ports: ports(data_type, operation)
            .into_iter()
            .map(|port| {
                let data = port.kind() == &PortKind::Data;
                PortDefinition {
                    id: port.id().to_owned(),
                    title: data.then(|| "Value".to_owned()),
                    kind: port.kind().clone(),
                    direction: port.direction().clone(),
                    data_type: port.data_type().cloned(),
                    default_value: (data && !get).then(|| data_type.default_value()),
                    control: (data && !get).then_some(match data_type {
                        VariableType::Boolean => ControlKind::Checkbox,
                        VariableType::Int => ControlKind::Integer,
                        VariableType::Float => ControlKind::Decimal,
                        VariableType::String => ControlKind::Text,
                    }),
                    show_control: data && !get,
                    max_connections: port.max_connections(),
                    pin_requirements: None,
                    range: None,
                }
            })
            .collect(),
        codegen: pulse_codegen::CodegenSpec {
            provider: "pulse.variable".to_owned(),
            config: {
                let data_type = match data_type {
                    VariableType::Boolean => "boolean",
                    VariableType::Int => "int64",
                    VariableType::Float => "float",
                    VariableType::String => "string",
                };
                let mut config = serde_json::json!({ "operation": if get { "get" } else { "set" }, "type": data_type, "port": "value" });
                if !get {
                    config["execution"] =
                        serde_json::json!({ "entry": "exec_in", "next": "exec_out" });
                }
                config
            },
        },
    })
}
