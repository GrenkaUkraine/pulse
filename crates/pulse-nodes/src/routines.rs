use crate::definition::{ControlKind, NodeCategory, NodeDefinition, NodeKind, PortDefinition};
use pulse_codegen::{
    expression::Expression,
    model::{EntryTarget, LoweredNode, Statement},
    module::{Effects, Function, Type},
};
use pulse_core::{
    graph::{RoutinePortNode, RoutineSignature},
    port::{PortDirection, PortKind},
    variable::VariableType,
};

pub fn cpp_type(data_type: VariableType) -> Type {
    match data_type {
        VariableType::Boolean => Type::Boolean,
        VariableType::Int => Type::Int64,
        VariableType::Float => Type::Float,
        VariableType::String => Type::String,
    }
}

pub fn symbol(signature: &RoutineSignature) -> String {
    let kind = if signature.is_event() {
        "event"
    } else {
        "function"
    };
    format!("pulse_{kind}_{}", signature.id.simple())
}

pub fn handler_symbol(signature: &RoutineSignature) -> String {
    if signature.processes_event() {
        format!("{}_handler", symbol(signature))
    } else {
        symbol(signature)
    }
}

pub fn result_type(signature: &RoutineSignature) -> String {
    format!("{}_result", symbol(signature))
}

pub fn result_fields(signature: &RoutineSignature) -> impl Iterator<Item = String> + '_ {
    signature.outputs.iter().enumerate().map(|(index, output)| {
        let name = output
            .name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("_");
        if name.is_empty() {
            format!("out_{}", index + 1)
        } else {
            format!("out_{}_{name}", index + 1)
        }
    })
}

fn data_port(
    id: String,
    title: String,
    ty: VariableType,
    direction: PortDirection,
    local: bool,
) -> PortDefinition {
    let is_input = direction == PortDirection::Input;
    PortDefinition {
        id,
        title: Some(title),
        kind: PortKind::Data,
        direction,
        data_type: Some(ty.data_type()),
        default_value: local.then(|| ty.default_value()),
        control: local.then_some(match ty {
            VariableType::Boolean => ControlKind::Checkbox,
            VariableType::Int => ControlKind::Integer,
            VariableType::Float => ControlKind::Decimal,
            VariableType::String => ControlKind::Text,
        }),
        show_control: local,
        max_connections: is_input.then_some(1),
        pin_requirements: None,
        range: None,
    }
}

fn execution_port(id: &str, direction: PortDirection) -> PortDefinition {
    let max_connections = (direction == PortDirection::Output).then_some(1);
    PortDefinition {
        id: id.to_owned(),
        title: None,
        kind: PortKind::Execution,
        direction,
        data_type: None,
        default_value: None,
        control: None,
        show_control: false,
        max_connections,
        pin_requirements: None,
        range: None,
    }
}

pub fn definition(signature: &RoutineSignature, role: RoutinePortNode) -> NodeDefinition {
    let event = signature.is_event();
    let mut ports = Vec::new();
    if event || signature.execution {
        if matches!(
            role,
            RoutinePortNode::Call | RoutinePortNode::Return | RoutinePortNode::Emit
        ) {
            ports.push(execution_port("exec_in", PortDirection::Input));
        }
        if matches!(
            role,
            RoutinePortNode::Call | RoutinePortNode::Inputs | RoutinePortNode::On
        ) {
            ports.push(execution_port("exec_out", PortDirection::Output));
        }
    }
    if role != RoutinePortNode::Return {
        let parameters = match role {
            RoutinePortNode::On => signature.event_payload(),
            RoutinePortNode::Emit => signature
                .event_processing
                .as_ref()
                .map_or(&[][..], |processing| processing.payload.as_slice()),
            _ => signature.parameters.as_slice(),
        };
        for parameter in parameters {
            let input = matches!(role, RoutinePortNode::Call | RoutinePortNode::Emit);
            ports.push(data_port(
                parameter.id.to_string(),
                parameter.name.clone(),
                parameter.data_type,
                if input {
                    PortDirection::Input
                } else {
                    PortDirection::Output
                },
                input,
            ));
        }
    }
    if role != RoutinePortNode::Inputs {
        for output in &signature.outputs {
            ports.push(data_port(
                output.id.to_string(),
                output.name.clone(),
                output.data_type,
                if role == RoutinePortNode::Call {
                    PortDirection::Output
                } else {
                    PortDirection::Input
                },
                false,
            ));
        }
    }
    NodeDefinition {
        id: role.type_id(signature.id),
        category: NodeCategory {
            id: if event { "events" } else { "functions" }.to_owned(),
            title: if event { "Events" } else { "Functions" }.to_owned(),
        },
        display_name: match role {
            RoutinePortNode::Call if event => format!("Trigger {}", signature.name),
            RoutinePortNode::On => format!("On {}", signature.name),
            RoutinePortNode::Emit => "Emit".to_owned(),
            RoutinePortNode::Call => signature.name.clone(),
            RoutinePortNode::Inputs => "Inputs".to_owned(),
            RoutinePortNode::Return => "Return".to_owned(),
        },
        description: if event {
            "Project event"
        } else {
            "Project function"
        }
        .to_owned(),
        kind: match role {
            RoutinePortNode::Call if event || signature.execution => NodeKind::Action,
            RoutinePortNode::On => NodeKind::Event,
            RoutinePortNode::Emit => NodeKind::Action,
            _ => NodeKind::Value,
        },
        icon: if event { "bolt" } else { "variable" }.to_owned(),
        requirements: None,
        order: 0,
        pin_groups: Vec::new(),
        ports,
        codegen: pulse_codegen::CodegenSpec {
            provider: "pulse.routine".to_owned(),
            config: serde_json::Value::Null,
        },
    }
}

pub fn lower(signature: &RoutineSignature, role: RoutinePortNode) -> LoweredNode {
    let arguments = || {
        signature
            .parameters
            .iter()
            .map(|parameter| {
                Expression::input(parameter.id.to_string(), cpp_type(parameter.data_type))
            })
            .collect()
    };
    let call = || Expression::Call {
        function: Function {
            symbol: symbol(signature),
            parameters: Vec::new(),
            returns: Type::Void,
            effects: Effects::Io,
            module: String::new(),
        },
        arguments: arguments(),
    };
    let fields = || {
        signature
            .outputs
            .iter()
            .map(|output| output.id.to_string())
            .zip(result_fields(signature))
            .collect()
    };
    match role {
        RoutinePortNode::Call if signature.is_event() || signature.execution => {
            let statement = if signature.outputs.is_empty() {
                Statement::Evaluate(call())
            } else {
                Statement::CaptureRoutine {
                    expression: call(),
                    result_type: result_type(signature),
                    fields: fields(),
                }
            };
            LoweredNode::Statement {
                entry: "exec_in".to_owned(),
                next: "exec_out".to_owned(),
                body: vec![statement],
                setup: Vec::new(),
            }
        }
        RoutinePortNode::On => LoweredNode::Entry {
            target: EntryTarget::Event,
            next: "exec_out".to_owned(),
        },
        RoutinePortNode::Emit => LoweredNode::Emit {
            call: Expression::Call {
                function: Function {
                    symbol: handler_symbol(signature),
                    parameters: Vec::new(),
                    returns: Type::Void,
                    effects: Effects::Io,
                    module: String::new(),
                },
                arguments: signature
                    .event_processing
                    .iter()
                    .flat_map(|p| &p.payload)
                    .map(|pin| Expression::input(pin.id.to_string(), cpp_type(pin.data_type)))
                    .collect(),
            },
        },
        RoutinePortNode::Inputs if signature.is_event() || signature.execution => {
            LoweredNode::Entry {
                target: if signature.is_event() {
                    EntryTarget::Event
                } else {
                    EntryTarget::Function
                },
                next: "exec_out".to_owned(),
            }
        }
        RoutinePortNode::Return if signature.execution => LoweredNode::Return {
            values: signature
                .outputs
                .iter()
                .map(|output| Expression::input(output.id.to_string(), cpp_type(output.data_type)))
                .collect(),
        },
        RoutinePortNode::Call => LoweredNode::RoutineCall {
            symbol: symbol(signature),
            arguments: arguments(),
            fields: fields(),
        },
        RoutinePortNode::Inputs | RoutinePortNode::Return => LoweredNode::Boundary,
    }
}

pub fn resolve(signatures: &[RoutineSignature], type_id: &str) -> Option<NodeDefinition> {
    if let Some((role, id)) = RoutinePortNode::parse(type_id) {
        signatures
            .iter()
            .find(|signature| {
                signature.id == id
                    && ((role == RoutinePortNode::Call && signature.is_callable())
                        || (signature.is_event() && role == RoutinePortNode::On)
                        || (signature.event_processing.is_some() && role == RoutinePortNode::Emit)
                        || signature.boundary_roles().any(|boundary| role == boundary))
            })
            .map(|signature| definition(signature, role))
    } else {
        crate::catalog::find(type_id)
    }
}
