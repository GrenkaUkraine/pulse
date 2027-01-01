mod build;
mod prepare;
mod render;
mod reuse;

pub(crate) use reuse::ReuseScope;

use crate::{analysis::Inputs, control_flow::ControlFlow, error::Error};
use pulse_codegen::{expression::Constant, model::LoweredNode, operation::Helper};
use pulse_core::{board::BoardDefinition, graph::Graph, value::Value};
use pulse_nodes::definition::NodeDefinition;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

pub(crate) fn constant_or_pin(value: Value) -> Result<Constant, String> {
    match value {
        Value::Bool(value) => Ok(Constant::Boolean(value)),
        Value::Int(value) => Ok(Constant::Integer(value)),
        Value::Float(value) => Ok(Constant::Float(value)),
        Value::String(value) => Ok(Constant::String(value)),
        Value::Pin(id) => Err(id),
    }
}

fn core_value(value: Constant) -> Value {
    match value {
        Constant::Boolean(value) => Value::Bool(value),
        Constant::Integer(value) => Value::Int(value),
        Constant::Float(value) => Value::Float(value),
        Constant::String(value) => Value::String(value),
    }
}

#[derive(Clone)]
pub(crate) struct Expression {
    pub code: String,
    pub value: Option<Value>,
    pub calls: BTreeSet<Uuid>,
    pub stable: bool,
}

pub(crate) struct Context<'a> {
    pub graph: &'a Graph,
    pub board: &'a BoardDefinition,
    pub definitions: BTreeMap<Uuid, NodeDefinition>,
    pub lowered: BTreeMap<Uuid, LoweredNode>,
    pub setup_flow: Option<ControlFlow>,
    pub loop_flow: Option<ControlFlow>,
    pub declarations: Vec<String>,
    pub setup_declarations: Vec<String>,
    pub loop_declarations: Vec<String>,
    pub variable_names: HashMap<Uuid, String>,
    pub used_modules: BTreeSet<String>,
    pub setup: Vec<String>,
    statements: HashMap<Uuid, String>,
    conditions: HashMap<Uuid, String>,
    inputs: Inputs,
    execution: HashMap<(Uuid, String), Uuid>,
    expressions: HashMap<(Uuid, String), Expression>,
    helpers: BTreeSet<Helper>,
    routine_calls: HashMap<Uuid, String>,
    reusable: Vec<reuse::ReusableExpression>,
    order: Vec<Uuid>,
}
impl Context<'_> {
    pub fn set_parameter(&mut self, id: Uuid, port: String, code: String) {
        self.expressions.insert(
            (id, port),
            Expression {
                code,
                value: None,
                calls: BTreeSet::new(),
                stable: true,
            },
        );
    }
    pub fn condition(&self, id: Uuid) -> Result<&str, Error> {
        self.conditions
            .get(&id)
            .map(String::as_str)
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: "Branch condition has no generated expression".to_owned(),
            })
    }
    pub fn statement(&self, id: Uuid) -> Result<&str, Error> {
        self.statements
            .get(&id)
            .map(String::as_str)
            .ok_or_else(|| Error::InvalidCodegen {
                node_id: id,
                message: "Node has no generated statements".to_owned(),
            })
    }
    pub fn next(&self, id: Uuid, port: &str) -> Option<Uuid> {
        self.execution.get(&(id, port.to_owned())).copied()
    }
}
