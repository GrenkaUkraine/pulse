use crate::{catalog::StandardTypes, definition::NodeDefinition, loader};
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/builtins.rs"));

pub(crate) fn standard_types() -> &'static StandardTypes {
    static TYPES: OnceLock<StandardTypes> = OnceLock::new();
    TYPES.get_or_init(|| {
        let types: StandardTypes = serde_json::from_str(include_str!("../builtins/types.json"))
            .expect("valid built-in data types");
        assert!(
            types.validate_storage(),
            "built-in storage types must match Core"
        );
        types
    })
}

pub(crate) fn definitions() -> impl Iterator<Item = NodeDefinition> {
    static DEFINITIONS: OnceLock<Vec<NodeDefinition>> = OnceLock::new();
    DEFINITIONS
        .get_or_init(|| {
            loader::load(include_str!("../builtins/categories.json"), NODE_FILES)
                .expect("valid built-in node catalog")
        })
        .iter()
        .cloned()
}

pub(crate) fn module_files() -> &'static [(&'static str, &'static str)] {
    MODULE_FILES
}
pub(crate) fn module_asset(path: &str) -> Option<&'static str> {
    MODULE_ASSETS
        .iter()
        .chain(MODULE_HEADER_FILES.iter())
        .find(|(name, _)| *name == path)
        .map(|(_, source)| *source)
}
