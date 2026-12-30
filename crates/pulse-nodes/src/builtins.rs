use crate::{definition::NodeDefinition, loader};
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/builtins.rs"));

pub(crate) fn definitions() -> impl Iterator<Item = NodeDefinition> {
    static DEFINITIONS: OnceLock<Vec<NodeDefinition>> = OnceLock::new();
    DEFINITIONS
        .get_or_init(|| {
            loader::load(
                include_str!("../builtins/categories.json"),
                NODE_FILES,
                TEMPLATE_FILES,
            )
            .expect("valid built-in node catalog")
        })
        .iter()
        .cloned()
}

pub(crate) fn template(path: &str) -> Option<&'static str> {
    TEMPLATE_FILES
        .iter()
        .find(|(name, _)| *name == path)
        .map(|(_, source)| *source)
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
