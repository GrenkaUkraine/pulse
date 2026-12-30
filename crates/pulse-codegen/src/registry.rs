pub use crate::model::LoweredNode;
use crate::{CodegenSpec, expression::Expression};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
pub trait Provider: Send + Sync {
    fn lower(
        &self,
        registry: &Registry,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String>;
}
#[derive(Default)]
pub struct Registry {
    providers: HashMap<String, Box<dyn Provider>>,
    modules: BTreeMap<String, crate::module::Module>,
}
impl Registry {
    pub fn register(&mut self, id: &str, provider: impl Provider + 'static) -> Result<(), String> {
        if id.trim().is_empty() || self.providers.contains_key(id) {
            return Err(format!("Invalid or duplicate codegen provider: {id}"));
        }
        self.providers.insert(id.to_owned(), Box::new(provider));
        Ok(())
    }
    pub fn register_module(&mut self, mut module: crate::module::Module) -> Result<(), String> {
        module.validate()?;
        if self.modules.contains_key(&module.id) {
            return Err(format!("Duplicate module: {}", module.id));
        }
        for function in module.exports.values_mut() {
            function.module = module.id.clone();
        }
        self.modules.insert(module.id.clone(), module);
        Ok(())
    }
    pub fn function(&self, module: &str, name: &str) -> Result<crate::module::Function, String> {
        self.modules
            .get(module)
            .and_then(|module| module.exports.get(name))
            .cloned()
            .ok_or_else(|| format!("Unknown function: {module}.{name}"))
    }
    pub fn module_files(
        &self,
        requested: &std::collections::BTreeSet<String>,
        backend: &str,
    ) -> Result<crate::module::ModuleFiles, String> {
        use std::collections::BTreeSet;
        fn visit(
            registry: &Registry,
            id: &str,
            visiting: &mut BTreeSet<String>,
            done: &mut BTreeSet<String>,
        ) -> Result<(), String> {
            if done.contains(id) {
                return Ok(());
            }
            if !visiting.insert(id.to_owned()) {
                return Err(format!("Cyclic module dependency: {id}"));
            }
            let module = registry
                .modules
                .get(id)
                .ok_or_else(|| format!("Unknown C++ module: {id}"))?;
            for dependency in &module.dependencies {
                visit(registry, dependency, visiting, done)?;
            }
            visiting.remove(id);
            done.insert(id.to_owned());
            Ok(())
        }
        let mut used = BTreeSet::new();
        for id in requested {
            visit(self, id, &mut BTreeSet::new(), &mut used)?;
        }
        let mut result = crate::module::ModuleFiles::default();
        let mut needs_arrays = false;
        for id in used {
            let module = &self.modules[&id];
            needs_arrays |= module.uses_arrays();
            if module
                .backend
                .as_ref()
                .is_some_and(|required| required != backend)
            {
                return Err(format!("Module {id} is unavailable for {backend}"));
            }
            result.headers.extend(module.headers.iter().cloned());
            result.libraries.extend(module.libraries.iter().cloned());
            if let Some(header) = &module.generated_header {
                result.headers.insert(header.clone());
                if result
                    .files
                    .insert(
                        format!("include/{header}"),
                        module.generated_header_source(),
                    )
                    .is_some()
                {
                    return Err(format!("Duplicate generated header: {header}"));
                }
            }
            for (header, asset) in &module.header_files {
                if result
                    .files
                    .insert(format!("include/{header}"), module.assets[asset].clone())
                    .is_some()
                {
                    return Err(format!("Duplicate module header: {header}"));
                }
            }
            for source in &module.sources {
                result.files.insert(
                    format!("src/pulse_generated/{id}/{source}"),
                    module.assets[source].clone(),
                );
            }
        }
        if needs_arrays {
            result.headers.insert("pulse/array.h".to_owned());
            if result
                .files
                .insert(
                    "include/pulse/array.h".to_owned(),
                    crate::module::ARRAY_HEADER.to_owned(),
                )
                .is_some()
            {
                return Err("Reserved module header: pulse/array.h".to_owned());
            }
        }
        Ok(result)
    }
    pub fn lower(
        &self,
        spec: &CodegenSpec,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
        self.providers
            .get(&spec.provider)
            .ok_or_else(|| format!("Unknown codegen provider: {}", spec.provider))?
            .lower(self, &spec.config, groups)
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
        _registry: &Registry,
        config: &serde_json::Value,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<LoweredNode, String> {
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
        let expression = inputs.fold(
            Expression::input(first.clone(), crate::module::Type::Int64),
            |left, right| Expression::Operation {
                operation: crate::operation::Operation::Add,
                arguments: vec![
                    left,
                    Expression::input(right.clone(), crate::module::Type::Int64),
                ],
            },
        );
        Ok(LoweredNode::Expression {
            output: config.output,
            expression,
        })
    }
}
pub fn create_standard() -> Registry {
    let mut registry = Registry::default();
    registry
        .register("pulse.reduce", ReduceProvider)
        .expect("unique built-in provider");
    registry
        .register("pulse.call", crate::call::CallProvider)
        .expect("unique built-in provider");
    registry
        .register("pulse.entry", crate::providers::EntryProvider)
        .expect("unique provider");
    registry
        .register("pulse.branch", crate::providers::BranchProvider)
        .expect("unique provider");
    registry
        .register("pulse.value", crate::providers::ValueProvider)
        .expect("unique provider");
    registry
        .register("pulse.operation", crate::providers::OperationProvider)
        .expect("unique provider");
    registry
        .register("pulse.sequence", crate::providers::SequenceProvider)
        .expect("unique provider");
    registry
        .register("pulse.variable", crate::providers::VariableProvider)
        .expect("unique provider");
    registry
}
pub fn standard() -> &'static Registry {
    static REGISTRY: std::sync::OnceLock<Registry> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(create_standard)
}
