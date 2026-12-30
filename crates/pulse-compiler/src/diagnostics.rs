use crate::{context::Context, error::Error, validation};
use pulse_core::graph::Graph;

pub fn check(graph: &Graph) -> Vec<Error> {
    let analysis = match validation::analyze(graph, pulse_nodes::registry::standard()) {
        Ok(analysis) => analysis,
        Err(errors) => return errors,
    };
    match Context::new(analysis) {
        Ok(mut context) => context.prepare_diagnostics(),
        Err(error) => vec![error],
    }
}
