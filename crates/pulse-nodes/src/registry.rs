use pulse_codegen::{module::Module, registry::Registry};
use std::sync::OnceLock;
pub fn standard() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut registry = pulse_codegen::registry::create_standard();
        for (path, json) in crate::builtins::module_files() {
            let mut module: Module = serde_json::from_str(json).expect("valid module metadata");
            let directory = path.rsplit_once('/').expect("module directory").0;
            for source in module.sources.iter().chain(module.header_files.values()) {
                let full = format!("{directory}/{source}");
                let text = crate::builtins::module_asset(&full).expect("embedded module source");
                module.assets.insert(source.clone(), text.to_owned());
            }
            registry
                .register_module(module)
                .expect("valid built-in module");
        }
        registry
    })
}
