use crate::definition::{NodeDefinition, PortDefinition};
use pulse_codegen::{
    expression::{Expression, Reference},
    model::{LoweredNode, Statement},
    module::Type,
};
use pulse_core::port::{DataType, PortDirection, PortKind};
use std::collections::HashMap;

pub use pulse_codegen::CodegenSpec as Codegen;

fn require_port<'a>(
    node: &'a NodeDefinition,
    id: &str,
    kind: PortKind,
    direction: PortDirection,
) -> Result<&'a PortDefinition, String> {
    node.ports
        .iter()
        .find(|port| port.id == id && port.kind == kind && port.direction == direction)
        .ok_or_else(|| format!("codegen references missing or incompatible port: {id}"))
}
fn data_port(
    node: &NodeDefinition,
    id: &str,
    direction: PortDirection,
    data_type: Type,
) -> Result<(), String> {
    let port = require_port(node, id, PortKind::Data, direction)?;
    if port.data_type != Some(port_type(data_type)?) {
        return Err(format!("Codegen type mismatch for {id}"));
    }
    Ok(())
}
fn validate_expression(
    node: &NodeDefinition,
    expression: &Expression,
    outputs: &HashMap<String, Type>,
    setup: bool,
) -> Result<(), String> {
    for (reference, data_type) in expression.references() {
        if setup && !matches!(reference, Reference::Project(_)) {
            return Err(
                "Initialization can only reference project settings and literals".to_owned(),
            );
        }
        match reference {
            Reference::Input(id) => data_port(node, id, PortDirection::Input, data_type)?,
            Reference::Local(id) => {
                data_port(node, id, PortDirection::Output, data_type)?;
                if require_port(node, id, PortKind::Data, PortDirection::Output)?
                    .default_value
                    .is_none()
                {
                    return Err(format!("Output {id} has no local default value"));
                }
            }
            Reference::Output(id) => {
                if outputs.get(id) != Some(&data_type) {
                    return Err(format!(
                        "Output {id} is missing, used before capture, or has an incompatible type"
                    ));
                }
            }
            Reference::Variable => {
                if !matches!(
                    data_type,
                    Type::Boolean | Type::Int64 | Type::Float | Type::String
                ) {
                    return Err("Invalid variable reference type".to_owned());
                }
            }
            Reference::Project(_) => {
                if data_type != Type::Int64 {
                    return Err("Project setting type mismatch".to_owned());
                }
            }
        }
    }
    Ok(())
}
fn validate_statement(
    node: &NodeDefinition,
    statement: &Statement,
    outputs: &mut HashMap<String, Type>,
    setup: bool,
) -> Result<(), String> {
    validate_expression(node, statement.expression(), outputs, setup)?;
    match statement {
        Statement::Evaluate(_) => {}
        Statement::Capture { output, expression } if !setup => {
            data_port(node, output, PortDirection::Output, expression.data_type())?;
            if outputs
                .insert(output.clone(), expression.data_type())
                .is_some()
            {
                return Err(format!("Output {output} is captured more than once"));
            }
        }
        Statement::SetVariable {
            data_type,
            expression,
        } if !setup => {
            if *data_type != expression.data_type() {
                return Err("Variable assignment type mismatch".to_owned());
            }
        }
        _ => {
            return Err(
                "Initialization cannot capture outputs or assign graph variables".to_owned(),
            );
        }
    }
    Ok(())
}
pub(crate) fn validate(node: &NodeDefinition) -> Result<(), String> {
    let lowered = node.lower(&node.initial_groups())?;
    let mut execution = Vec::new();
    let mut outputs = HashMap::new();
    match &lowered {
        LoweredNode::Boundary
        | LoweredNode::Emit { .. }
        | LoweredNode::Return { .. }
        | LoweredNode::RoutineCall { .. } => {
            return Err(
                "Graph boundaries and routine calls are reserved for project routines".to_owned(),
            );
        }
        LoweredNode::Entry { next, .. } => {
            require_port(node, next, PortKind::Execution, PortDirection::Output)?;
            execution.push(next.as_str());
        }
        LoweredNode::Expression { output, expression } => {
            validate_expression(node, expression, &outputs, false)?;
            if expression.has_io() {
                return Err("IO calls require Execution ports".to_owned());
            }
            data_port(node, output, PortDirection::Output, expression.data_type())?;
            outputs.insert(output.clone(), expression.data_type());
        }
        LoweredNode::Statement {
            entry,
            next,
            body,
            setup,
        } => {
            require_port(node, entry, PortKind::Execution, PortDirection::Input)?;
            require_port(node, next, PortKind::Execution, PortDirection::Output)?;
            execution.extend([entry.as_str(), next.as_str()]);
            for statement in setup {
                validate_statement(node, statement, &mut HashMap::new(), true)?;
            }
            for statement in body {
                validate_statement(node, statement, &mut outputs, false)?;
            }
        }
        LoweredNode::Branch {
            entry,
            condition,
            when_true,
            when_false,
        } => {
            require_port(node, entry, PortKind::Execution, PortDirection::Input)?;
            require_port(node, when_true, PortKind::Execution, PortDirection::Output)?;
            require_port(node, when_false, PortKind::Execution, PortDirection::Output)?;
            if when_true == when_false {
                return Err("Branch outputs must be different".to_owned());
            }
            if condition.data_type() != Type::Boolean || condition.has_io() {
                return Err(
                    "Branch condition must be a boolean expression without IO calls".to_owned(),
                );
            }
            validate_expression(node, condition, &outputs, false)?;
            execution.extend([entry.as_str(), when_true.as_str(), when_false.as_str()]);
        }
    }
    for port in &node.ports {
        if port.kind == PortKind::Execution && !execution.contains(&port.id.as_str()) {
            return Err(format!("Unused Execution port: {}", port.id));
        }
        if port.kind == PortKind::Data
            && port.direction == PortDirection::Output
            && !outputs.contains_key(&port.id)
        {
            return Err(format!("Data output has no generated value: {}", port.id));
        }
    }
    Ok(())
}
pub fn port_type(data_type: Type) -> Result<DataType, String> {
    Ok(match data_type {
        Type::Int64 => DataType::Int,
        Type::Boolean => DataType::Bool,
        Type::Float => DataType::Float,
        Type::String => DataType::String,
        Type::Pin => DataType::Pin,
        Type::Void | Type::Int64Array => {
            return Err("C++ type is not a scalar data port type".to_owned());
        }
    })
}
