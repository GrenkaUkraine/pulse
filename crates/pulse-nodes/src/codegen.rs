use crate::definition::{NodeDefinition, PortDefinition};
use pulse_core::port::{DataType, PortDirection, PortKind};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryTarget {
    Setup,
    Loop,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchOutputs {
    #[serde(rename = "true")]
    pub when_true: String,
    #[serde(rename = "false")]
    pub when_false: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputStorage {
    Temporary,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputDefinition {
    pub storage: OutputStorage,
}

#[derive(Clone, Debug)]
pub enum Codegen {
    Registered(pulse_codegen::CodegenSpec),
    Entry {
        target: EntryTarget,
        next: String,
    },
    Statement {
        entry: String,
        next: String,
        template: String,
        outputs: BTreeMap<String, OutputDefinition>,
        setup: Vec<String>,
    },
    Expression {
        output: String,
        template: String,
    },
    Branch {
        entry: String,
        condition: String,
        branches: BranchOutputs,
    },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "behavior", rename_all = "lowercase", deny_unknown_fields)]
enum BuiltinCodegen {
    Entry {
        target: EntryTarget,
        next: String,
    },
    Statement {
        entry: String,
        next: String,
        template: String,
        #[serde(default)]
        outputs: BTreeMap<String, OutputDefinition>,
        #[serde(default)]
        setup: Vec<String>,
    },
    Expression {
        output: String,
        template: String,
    },
    Branch {
        entry: String,
        condition: String,
        branches: BranchOutputs,
    },
}

impl<'de> Deserialize<'de> for Codegen {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        let value = serde_json::Value::deserialize(deserializer)?;
        if value.get("use").is_some() {
            return serde_json::from_value(value)
                .map(Self::Registered)
                .map_err(D::Error::custom);
        }
        let value: BuiltinCodegen = serde_json::from_value(value).map_err(D::Error::custom)?;
        Ok(match value {
            BuiltinCodegen::Entry { target, next } => Self::Entry { target, next },
            BuiltinCodegen::Statement {
                entry,
                next,
                template,
                outputs,
                setup,
            } => Self::Statement {
                entry,
                next,
                template,
                outputs,
                setup,
            },
            BuiltinCodegen::Expression { output, template } => {
                Self::Expression { output, template }
            }
            BuiltinCodegen::Branch {
                entry,
                condition,
                branches,
            } => Self::Branch {
                entry,
                condition,
                branches,
            },
        })
    }
}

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

pub(crate) fn validate(node: &NodeDefinition, templates: &[(&str, &str)]) -> Result<(), String> {
    let execution: Vec<&str>;
    let template;
    let mut setup_templates: &[String] = &[];
    match &node.codegen {
        Codegen::Registered(spec) => {
            let groups = crate::pin_groups::identities(&node.initial_groups());
            let lowered = crate::registry::standard().lower(spec, &groups)?;
            for (id, data_type) in lowered.expression().typed_inputs() {
                let port = require_port(node, id, PortKind::Data, PortDirection::Input)?;
                if port.data_type.as_ref() != Some(&port_type(data_type)?) {
                    return Err(format!("C++ argument type mismatch for {id}"));
                }
            }
            match &lowered {
                pulse_codegen::registry::LoweredNode::Expression { output, expression } => {
                    let port = require_port(node, output, PortKind::Data, PortDirection::Output)?;
                    if port.data_type.as_ref() != Some(&port_type(expression.data_type())?) {
                        return Err("C++ return type does not match output port".to_owned());
                    }
                    if node
                        .ports
                        .iter()
                        .filter(|port| {
                            port.kind == PortKind::Data && port.direction == PortDirection::Output
                        })
                        .count()
                        != 1
                    {
                        return Err("Expression requires exactly one output".to_owned());
                    }
                }
                pulse_codegen::registry::LoweredNode::Statement { entry, next, .. } => {
                    require_port(node, entry, PortKind::Execution, PortDirection::Input)?;
                    require_port(node, next, PortKind::Execution, PortDirection::Output)?;
                    if node.ports.iter().any(|port| {
                        port.kind == PortKind::Data && port.direction == PortDirection::Output
                    }) {
                        return Err("Void calls cannot produce data outputs".to_owned());
                    }
                }
            }
            for port in node
                .ports
                .iter()
                .filter(|port| port.kind == PortKind::Execution)
            {
                if !matches!(&lowered,pulse_codegen::registry::LoweredNode::Statement { entry,next,.. } if port.id == *entry || port.id == *next)
                {
                    return Err("Unused execution port".to_owned());
                }
            }
            return Ok(());
        }
        Codegen::Entry { next, .. } => {
            require_port(node, next, PortKind::Execution, PortDirection::Output)?;
            execution = vec![next];
            template = None;
        }
        Codegen::Statement {
            entry,
            next,
            template: path,
            outputs,
            setup,
        } => {
            setup_templates = setup;
            require_port(node, entry, PortKind::Execution, PortDirection::Input)?;
            require_port(node, next, PortKind::Execution, PortDirection::Output)?;
            for id in outputs.keys() {
                require_port(node, id, PortKind::Data, PortDirection::Output)?;
            }
            for port in &node.ports {
                if port.kind == PortKind::Data
                    && port.direction == PortDirection::Output
                    && !outputs.contains_key(&port.id)
                {
                    return Err(format!(
                        "statement output has no storage definition: {}",
                        port.id
                    ));
                }
            }
            execution = vec![entry, next];
            template = Some(path);
        }
        Codegen::Expression {
            output,
            template: path,
        } => {
            require_port(node, output, PortKind::Data, PortDirection::Output)?;
            if node
                .ports
                .iter()
                .filter(|port| {
                    port.kind == PortKind::Data && port.direction == PortDirection::Output
                })
                .count()
                != 1
            {
                return Err("expression must have exactly one data output".to_owned());
            }
            execution = Vec::new();
            template = Some(path);
        }
        Codegen::Branch {
            entry,
            condition,
            branches,
        } => {
            require_port(node, entry, PortKind::Execution, PortDirection::Input)?;
            let condition = require_port(node, condition, PortKind::Data, PortDirection::Input)?;
            if condition.data_type != Some(DataType::Bool) {
                return Err("branch condition must be boolean".to_owned());
            }
            require_port(
                node,
                &branches.when_true,
                PortKind::Execution,
                PortDirection::Output,
            )?;
            require_port(
                node,
                &branches.when_false,
                PortKind::Execution,
                PortDirection::Output,
            )?;
            if branches.when_true == branches.when_false {
                return Err("branch outputs must be different".to_owned());
            }
            execution = vec![entry, &branches.when_true, &branches.when_false];
            template = None;
        }
    }
    for port in &node.ports {
        if port.kind == PortKind::Execution && !execution.contains(&port.id.as_str()) {
            return Err(format!(
                "execution port is not used by codegen: {}",
                port.id
            ));
        }
        if port.kind == PortKind::Data
            && port.direction == PortDirection::Output
            && matches!(node.codegen, Codegen::Entry { .. } | Codegen::Branch { .. })
        {
            return Err("entry and branch cannot produce data outputs".to_owned());
        }
    }
    for (path, setup) in template
        .into_iter()
        .map(|path| (path, false))
        .chain(setup_templates.iter().map(|path| (path, true)))
    {
        let source = templates
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, source)| *source)
            .ok_or_else(|| format!("template not found: {path}"))?;
        validate_template(node, source, setup).map_err(|message| format!("{path}: {message}"))?;
    }
    Ok(())
}

fn validate_template(node: &NodeDefinition, mut source: &str, setup: bool) -> Result<(), String> {
    if source.trim().is_empty() {
        return Err("template must not be empty".to_owned());
    }
    let mut referenced_outputs = HashSet::new();
    while let Some(start) = source.find("{{") {
        if source[..start].contains("}}") {
            return Err("unexpected closing template delimiter".to_owned());
        }
        source = &source[start + 2..];
        let end = source
            .find("}}")
            .ok_or_else(|| "unclosed template parameter".to_owned())?;
        let parameter = source[..end].trim();
        let (namespace, id) = parameter
            .split_once('.')
            .ok_or_else(|| format!("invalid template parameter: {parameter}"))?;
        match namespace {
            "project" if id == "serial_baud_rate" => {}
            "input" | "output" | "value" if setup => {
                return Err("setup templates can only reference project settings".to_owned());
            }
            "input" => {
                require_port(node, id, PortKind::Data, PortDirection::Input)?;
            }
            "output" => {
                referenced_outputs.insert(id.to_owned());
                require_port(node, id, PortKind::Data, PortDirection::Output)?;
                if !matches!(&node.codegen, Codegen::Statement { outputs, .. } if outputs.contains_key(id))
                {
                    return Err(format!("output has no temporary storage: {id}"));
                }
            }
            "value" => {
                let port = require_port(node, id, PortKind::Data, PortDirection::Output)?;
                if !matches!(&node.codegen, Codegen::Expression { output, .. } if output == id)
                    || port.default_value.is_none()
                {
                    return Err(format!("output has no local default value: {id}"));
                }
            }
            _ => return Err(format!("unknown template namespace: {namespace}")),
        }
        source = &source[end + 2..];
    }
    if source.contains("}}") {
        return Err("unexpected closing template delimiter".to_owned());
    }
    if !setup && let Codegen::Statement { outputs, .. } = &node.codegen {
        for id in outputs.keys() {
            if !referenced_outputs.contains(id) {
                return Err(format!(
                    "template does not reference its temporary output: {id}"
                ));
            }
        }
    }
    Ok(())
}

fn port_type(data_type: pulse_codegen::module::Type) -> Result<DataType, String> {
    use pulse_codegen::module::Type;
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
impl Codegen {
    pub fn registered_next(&self) -> Option<String> {
        if let Self::Registered(spec) = self
            && let Ok(pulse_codegen::registry::LoweredNode::Statement { next, .. }) =
                crate::registry::standard().lower(spec, &BTreeMap::new())
        {
            return Some(next);
        }
        None
    }
}
