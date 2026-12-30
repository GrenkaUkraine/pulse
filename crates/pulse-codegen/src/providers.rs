use crate::{
    expression::{Expression, Reference},
    model::{EntryTarget, LoweredNode, Statement},
    module::Type,
    operation::Operation,
    registry::{Provider, Registry},
    spec::{self, StatementSpec},
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Execution {
    pub entry: String,
    pub next: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryConfig {
    target: EntryTarget,
    next: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BranchConfig {
    entry: String,
    condition: String,
    #[serde(rename = "true")]
    when_true: String,
    #[serde(rename = "false")]
    when_false: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ValueConfig {
    port: String,
    #[serde(rename = "type")]
    data_type: Type,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OperationConfig {
    operation: Operation,
    arguments: Vec<String>,
    output: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SequenceConfig {
    execution: Execution,
    steps: Vec<StatementSpec>,
    #[serde(default)]
    setup: Vec<StatementSpec>,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum VariableOperation {
    Get,
    Set,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VariableConfig {
    operation: VariableOperation,
    #[serde(rename = "type")]
    data_type: Type,
    port: String,
    execution: Option<Execution>,
}

pub struct EntryProvider;
impl Provider for EntryProvider {
    fn lower(
        &self,
        _: &Registry,
        config: &serde_json::Value,
        _: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: EntryConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        Ok(LoweredNode::Entry {
            target: config.target,
            next: config.next,
        })
    }
}
pub struct BranchProvider;
impl Provider for BranchProvider {
    fn lower(
        &self,
        _: &Registry,
        config: &serde_json::Value,
        _: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: BranchConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        Ok(LoweredNode::Branch {
            entry: config.entry,
            condition: Expression::input(config.condition, Type::Boolean),
            when_true: config.when_true,
            when_false: config.when_false,
        })
    }
}
pub struct ValueProvider;
impl Provider for ValueProvider {
    fn lower(
        &self,
        _: &Registry,
        config: &serde_json::Value,
        _: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: ValueConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        Ok(LoweredNode::Expression {
            output: config.port.clone(),
            expression: Expression::Reference {
                reference: Reference::Local(config.port),
                data_type: config.data_type,
            },
        })
    }
}
pub struct OperationProvider;
impl Provider for OperationProvider {
    fn lower(
        &self,
        _: &Registry,
        config: &serde_json::Value,
        _: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: OperationConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        if config.arguments.len() != config.operation.inputs().len() {
            return Err("Operation argument count does not match its signature".to_owned());
        }
        let arguments = config
            .arguments
            .into_iter()
            .zip(config.operation.inputs())
            .map(|(id, data_type)| Expression::input(id, *data_type))
            .collect();
        Ok(LoweredNode::Expression {
            output: config.output,
            expression: spec::operation(config.operation, arguments)?,
        })
    }
}
pub struct SequenceProvider;
impl Provider for SequenceProvider {
    fn lower(
        &self,
        registry: &Registry,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: SequenceConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        Ok(LoweredNode::Statement {
            entry: config.execution.entry,
            next: config.execution.next,
            body: config
                .steps
                .into_iter()
                .map(|step| step.lower(registry, groups))
                .collect::<Result<_, _>>()?,
            setup: config
                .setup
                .into_iter()
                .map(|step| step.lower(registry, groups))
                .collect::<Result<_, _>>()?,
        })
    }
}
pub struct VariableProvider;
impl Provider for VariableProvider {
    fn lower(
        &self,
        _: &Registry,
        config: &serde_json::Value,
        _: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        let config: VariableConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        if !matches!(
            config.data_type,
            Type::Boolean | Type::Int64 | Type::Float | Type::String
        ) {
            return Err("Invalid variable type".to_owned());
        }
        match (config.operation, config.execution) {
            (VariableOperation::Get, None) => Ok(LoweredNode::Expression {
                output: config.port,
                expression: Expression::Reference {
                    reference: Reference::Variable,
                    data_type: config.data_type,
                },
            }),
            (VariableOperation::Set, Some(flow)) => Ok(LoweredNode::Statement {
                entry: flow.entry,
                next: flow.next,
                body: vec![Statement::SetVariable {
                    data_type: config.data_type,
                    expression: Expression::input(config.port, config.data_type),
                }],
                setup: Vec::new(),
            }),
            _ => Err("Variable setters need Execution ports; getters cannot have them".to_owned()),
        }
    }
}
