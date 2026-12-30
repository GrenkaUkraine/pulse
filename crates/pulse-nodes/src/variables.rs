use crate::{
    codegen::Codegen,
    definition::{ControlKind, NodeCategory, NodeDefinition, NodeKind, PortDefinition},
};
use pulse_core::{
    port::PortKind,
    variable::{VariableOperation, parse_type, ports},
};
use std::collections::BTreeMap;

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
                    control: (data && !get).then_some(match data_type.id() {
                        "boolean" => ControlKind::Checkbox,
                        "int" => ControlKind::Integer,
                        "float" => ControlKind::Decimal,
                        _ => ControlKind::Text,
                    }),
                    show_control: data && !get,
                    max_connections: port.max_connections(),
                    pin_requirements: None,
                    range: None,
                }
            })
            .collect(),
        codegen: if get {
            Codegen::Expression {
                output: "value".to_owned(),
                template: "templates/arduino/variable-get.cpp.tpl".to_owned(),
            }
        } else {
            Codegen::Statement {
                entry: "exec_in".to_owned(),
                next: "exec_out".to_owned(),
                template: "templates/arduino/variable-set.cpp.tpl".to_owned(),
                outputs: BTreeMap::new(),
                setup: Vec::new(),
            }
        },
    })
}
