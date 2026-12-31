mod execution;
mod project;
pub(crate) mod routines;

use crate::error::Error;
pub use project::generate_project_with_registry;
use pulse_core::graph::Graph;

pub struct GeneratedProject {
    pub source: String,
    pub files: std::collections::BTreeMap<String, String>,
    pub libraries: Vec<String>,
}

pub fn generate_project(graph: &Graph) -> Result<GeneratedProject, Error> {
    generate_project_with_registry(graph, pulse_nodes::registry::standard())
}

pub fn generate(graph: &Graph) -> Result<String, Error> {
    generate_with_registry(graph, pulse_nodes::registry::standard())
}

pub fn generate_with_registry(
    graph: &Graph,
    registry: &pulse_codegen::registry::Registry,
) -> Result<String, Error> {
    Ok(generate_project_with_registry(graph, registry)?.source)
}
