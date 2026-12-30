use crate::{CodegenSpec, expression::Expression};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
pub struct LoweredExpression {
    pub output: String,
    pub expression: Expression,
}
pub trait Provider: Send + Sync {
    fn lower(
        &self,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredExpression, String>;
}
#[derive(Default)]
pub struct Registry {
    providers: HashMap<String, Box<dyn Provider>>,
}
impl Registry {
    pub fn register(&mut self, id: &str, provider: impl Provider + 'static) -> Result<(), String> {
        if id.trim().is_empty() || self.providers.contains_key(id) {
            return Err(format!("Invalid or duplicate codegen provider: {id}"));
        }
        self.providers.insert(id.to_owned(), Box::new(provider));
        Ok(())
    }
    pub fn lower(
        &self,
        spec: &CodegenSpec,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredExpression, String> {
        self.providers
            .get(&spec.provider)
            .ok_or_else(|| format!("Unknown codegen provider: {}", spec.provider))?
            .lower(&spec.config, groups)
    }
}
pub struct ReduceProvider;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReduceConfig {
    operation: String,
    inputs: GroupInput,
    output: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupInput {
    group: String,
}
impl Provider for ReduceProvider {
    fn lower(
        &self,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredExpression, String> {
        let config: ReduceConfig =
            serde_json::from_value(config.clone()).map_err(|error| error.to_string())?;
        if config.operation != "add" {
            return Err(format!(
                "Unsupported reduction operation: {}",
                config.operation
            ));
        }
        let inputs = groups
            .get(&config.inputs.group)
            .ok_or_else(|| format!("Unknown pin group: {}", config.inputs.group))?;
        let mut inputs = inputs.iter();
        let first = inputs
            .next()
            .ok_or_else(|| "Reduction requires inputs".to_owned())?;
        let expression = inputs.fold(Expression::Input(first.clone()), |left, right| {
            Expression::Add(Box::new(left), Box::new(Expression::Input(right.clone())))
        });
        Ok(LoweredExpression {
            output: config.output,
            expression,
        })
    }
}
pub fn standard() -> &'static Registry {
    static REGISTRY: std::sync::OnceLock<Registry> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = Registry::default();
        registry
            .register("pulse.reduce", ReduceProvider)
            .expect("unique built-in provider");
        registry
    })
}
