use crate::{
    model::{LoweredNode, Statement},
    module::{Effects, Type},
    providers::Execution,
    registry::{Provider, Registry},
    spec::{Argument, CallSpec, StatementSpec},
};
use serde::Deserialize;
use std::collections::BTreeMap;
pub struct CallProvider;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    module: String,
    function: String,
    #[serde(default)]
    arguments: Vec<Argument>,
    output: Option<String>,
    execution: Option<Execution>,
    #[serde(default)]
    setup: Vec<StatementSpec>,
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
        let expression = CallSpec {
            module: config.module,
            function: config.function,
            arguments: config.arguments,
        }
        .lower(registry, groups)?;
        if let Some(flow) = config.execution {
            let body = match config.output {
                Some(output) if function.returns != Type::Void => {
                    vec![Statement::Capture { output, expression }]
                }
                None if function.returns == Type::Void => vec![Statement::Evaluate(expression)],
                _ => {
                    return Err(
                        "Executed calls must bind their return value or return void".to_owned()
                    );
                }
            };
            return Ok(LoweredNode::Statement {
                entry: flow.entry,
                next: flow.next,
                body,
                setup: config
                    .setup
                    .into_iter()
                    .map(|step| step.lower(registry, groups))
                    .collect::<Result<_, _>>()?,
            });
        }
        match config.output {
            Some(output)
                if function.returns != Type::Void
                    && function.effects != Effects::Io
                    && config.setup.is_empty() =>
            {
                Ok(LoweredNode::Expression { output, expression })
            }
            _ => Err("Value calls need an output and no IO effects or initialization".to_owned()),
        }
    }
}
