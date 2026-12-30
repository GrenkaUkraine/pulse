use crate::{
    expression::Expression,
    module::{Effects, Type},
    registry::{LoweredNode, Provider, Registry},
};
use serde::Deserialize;
use std::collections::BTreeMap;
pub struct CallProvider;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    module: String,
    function: String,
    arguments: Vec<Argument>,
    output: Option<String>,
    execution: Option<Execution>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Argument {
    Port(String),
    Group(GroupArgument),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupArgument {
    group: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Execution {
    entry: String,
    next: String,
}
impl Provider for CallProvider {
    fn lower(
        &self,
        registry: &Registry,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: Config =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        let function = registry.function(&config.module, &config.function)?;
        if config.arguments.len() != function.parameters.len() {
            return Err("C++ call argument count does not match its signature".to_owned());
        }
        let arguments = config
            .arguments
            .into_iter()
            .zip(&function.parameters)
            .map(|(argument, parameter)| match argument {
                Argument::Port(id)
                    if parameter.data_type != Type::Int64Array && !id.trim().is_empty() =>
                {
                    Ok(Expression::Input(id))
                }
                Argument::Group(group) if parameter.data_type == Type::Int64Array => {
                    let inputs = groups
                        .get(&group.group)
                        .ok_or_else(|| format!("Unknown pin group: {}", group.group))?;
                    if inputs.is_empty() {
                        return Err("C++ array arguments must not be empty".to_owned());
                    }
                    Ok(Expression::Int64Array(
                        inputs.iter().cloned().map(Expression::Input).collect(),
                    ))
                }
                _ => Err(format!(
                    "Invalid C++ argument binding for {}",
                    parameter.name
                )),
            })
            .collect::<Result<Vec<_>, String>>()?;
        let returns = function.returns;
        let effects = function.effects;
        let expression = Expression::Call {
            function,
            arguments,
        };
        match (config.output, config.execution) {
            (Some(output), None) if returns != Type::Void && effects != Effects::Io => {
                Ok(LoweredNode::Expression { output, expression })
            }
            (None, Some(flow))
                if returns == Type::Void
                    && !flow.entry.is_empty()
                    && !flow.next.is_empty()
                    && flow.entry != flow.next =>
            {
                Ok(LoweredNode::Statement {
                    entry: flow.entry,
                    next: flow.next,
                    expression,
                })
            }
            _ => Err(
                "A value call needs an output and no IO effects; a void call needs Execution ports"
                    .to_owned(),
            ),
        }
    }
}
