mod analysis;
mod context;
mod control_flow;
pub mod diagnostics;
pub mod error;
pub mod generation;
mod liveness;
mod storage;
mod structured_flow;
mod symbols;
pub mod validation;

pub use generation::{
    GeneratedProject, generate, generate_project, generate_project_with_registry,
    generate_with_registry,
};

pub use pulse_codegen::registry::Registry;
