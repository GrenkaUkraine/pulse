mod module_files;

use crate::CodegenSpec;
pub use crate::{
    model::LoweredNode,
    providers::{ReduceProvider, create_standard},
};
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
pub fn standard() -> &'static Registry {
    static REGISTRY: std::sync::OnceLock<Registry> = std::sync::OnceLock::new();
    REGISTRY.get_or_init(create_standard)
}
