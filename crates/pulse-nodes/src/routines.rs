use crate::definition::{ControlKind, NodeCategory, NodeDefinition, NodeKind, PortDefinition};
use pulse_codegen::{
    expression::Expression,
    model::{EntryTarget, LoweredNode, Statement},
    module::{Effects, Function, Type},
};
use pulse_core::{
    graph::{Graph, RoutineParameter, RoutinePortNode, RoutineSignature},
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

pub struct RoutineSymbols(std::collections::BTreeMap<String, String>);

impl RoutineSymbols {
    pub fn new(project: &Graph) -> Self {
        Self(unique_symbols(project.routines().iter().map(|routine| {
            let signature = &routine.signature;
            let prefix = if signature.is_event() {
                "pulse_event_"
            } else {
                "pulse_function_"
            };
            (
                signature.id.simple().to_string(),
                format!("{prefix}{}", name_component(&signature.name)),
            )
        })))
    }

    pub fn symbol(&self, signature: &RoutineSignature) -> &str {
        &self.0[&signature.id.simple().to_string()]
    }

    pub fn handler_symbol(&self, signature: &RoutineSignature) -> String {
        let name = self.symbol(signature);
        if signature.processes_event() {
            format!(
                "pulse_handler_{}",
                name.strip_prefix("pulse_event_").unwrap_or(name)
            )
        } else {
            name.to_owned()
        }
    }

    pub fn result_type(&self, signature: &RoutineSignature) -> String {
        let name = self.symbol(signature);
        format!(
            "pulse_result_type_{}",
            name.strip_prefix("pulse_function_").unwrap_or(name)
        )
    }
}

fn name_component(name: &str) -> String {
    let slug = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_ascii_lowercase();
    if slug.is_empty() {
        "unnamed".to_owned()
    } else {
        slug
    }
}

fn unique_symbols(
    items: impl IntoIterator<Item = (String, String)>,
) -> std::collections::BTreeMap<String, String> {
    use std::collections::{BTreeMap, BTreeSet};
    let items: BTreeMap<_, _> = items.into_iter().collect();
    let reserved: BTreeSet<_> = items.values().cloned().collect();
    let mut used = BTreeSet::new();
    items
        .into_iter()
        .map(|(id, base)| {
            if used.insert(base.clone()) {
                return (id, base);
            }
            let suffix = &id;
            let name = (8..=suffix.len())
                .map(|length| &suffix[suffix.len() - length..])
                .map(|suffix| format!("{base}_{suffix}"))
                .find(|name| !reserved.contains(name) && !used.contains(name))
                .unwrap_or_else(|| {
                    (2..)
                        .map(|index| format!("{base}_{suffix}_{index}"))
                        .find(|name| !reserved.contains(name) && !used.contains(name))
                        .expect("unique C++ name")
                });
            used.insert(name.clone());
            (id, name)
        })
        .collect()
}

fn pin_symbols(pins: &[RoutineParameter], prefix: &str) -> Vec<String> {
    let names = unique_symbols(pins.iter().map(|pin| {
        (
            pin.id.simple().to_string(),
            format!("{prefix}{}", name_component(&pin.name)),
        )
    }));
    pins.iter()
        .map(|pin| names[&pin.id.simple().to_string()].clone())
        .collect()
}

pub fn argument_names(parameters: &[RoutineParameter]) -> Vec<String> {
    pin_symbols(parameters, "arg_")
}

pub fn result_fields(signature: &RoutineSignature) -> Vec<String> {
    pin_symbols(&signature.outputs, "out_")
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

pub fn lower(
    signature: &RoutineSignature,
    role: RoutinePortNode,
    symbols: &RoutineSymbols,
) -> LoweredNode {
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
            symbol: symbols.symbol(signature).to_owned(),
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
                    result_type: symbols.result_type(signature),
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
                    symbol: symbols.handler_symbol(signature),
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
            symbol: symbols.symbol(signature).to_owned(),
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
