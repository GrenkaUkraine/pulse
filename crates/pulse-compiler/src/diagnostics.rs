use crate::{context::Context, error::Error, validation};
use pulse_core::graph::Graph;

pub fn check(graph: &Graph) -> Vec<Error> {
    let validated = match validation::inspect(graph) {
        Ok(validated) => validated,
        Err(errors) => return errors,
    };
    let board = graph.project().board().expect("validated project board");
    if board.target.backend != "arduino" {
        return vec![Error::UnsupportedBackend(board.target.backend.clone())];
    }
    match Context::new(
        graph,
        board,
        &validated.nodes,
        pulse_codegen::registry::standard(),
    ) {
        Ok(mut context) => context.prepare_diagnostics(),
        Err(error) => vec![error],
    }
}
