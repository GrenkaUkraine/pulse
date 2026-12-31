use crate::{context::Context, error::Error, validation};
use pulse_core::graph::Graph;
use uuid::Uuid;

pub struct Diagnostic {
    pub graph_id: Uuid,
    pub error: Error,
}

pub fn check(graph: &Graph) -> Vec<Error> {
    check_scoped(graph)
        .into_iter()
        .map(|diagnostic| diagnostic.error)
        .collect()
}

pub fn check_scoped(graph: &Graph) -> Vec<Diagnostic> {
    let registry = pulse_nodes::registry::standard();
    let main_errors = match validation::analyze(graph, registry) {
        Ok(analysis) => match Context::new(analysis) {
            Ok(mut context) => context.prepare_diagnostics(),
            Err(error) => vec![error],
        },
        Err(errors) => errors,
    };
    let mut diagnostics: Vec<_> = main_errors
        .into_iter()
        .map(|error| Diagnostic {
            graph_id: graph.id(),
            error,
        })
        .collect();
    if let Err(routine_errors) = crate::generation::routines::render(graph, registry) {
        diagnostics.extend(routine_errors);
    }
    diagnostics
}
