mod flow;
mod nodes;
mod pins;

use self::{
    flow::{find_entry, validate_data_order, visit_nodes},
    nodes::validate_node,
};
use crate::{control_flow::ControlFlow, error::Error};
use pulse_codegen::model::EntryTarget;
use pulse_core::{connection::Connection, graph::Graph, port::PortKind};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
pub struct ValidationResult {
    pub setup: Option<Uuid>,
    pub loop_entry: Option<Uuid>,
    pub nodes: Vec<Uuid>,
}

pub fn validate(graph: &Graph) -> Result<ValidationResult, Error> {
    inspect(graph).map_err(|errors| errors.into_iter().next().expect("non-empty error report"))
}

pub fn inspect(graph: &Graph) -> Result<ValidationResult, Vec<Error>> {
    let board = graph
        .project()
        .board()
        .ok_or_else(|| vec![Error::UnknownBoard(graph.project().board_id().to_owned())])?;
    let mut nodes: Vec<_> = graph.nodes().collect();
    nodes.sort_by_key(|node| node.id());
    let mut errors = Vec::new();
    let mut roots = Vec::new();
    let mut entry = |target| match find_entry(&nodes, target) {
        Ok(id) => {
            roots.extend(id);
            id
        }
        Err(error) => {
            if let Error::DuplicateEntryPoint { node_ids, .. } = &error {
                roots.extend(node_ids);
            }
            errors.push(error);
            None
        }
    };
    let setup = entry(EntryTarget::Setup);
    let loop_entry = entry(EntryTarget::Loop);
    let mut execution = HashMap::<Uuid, Vec<&Connection>>::new();
    let mut data = HashMap::<Uuid, Vec<&Connection>>::new();
    let mut connected_inputs = HashSet::new();
    for connection in graph.connections() {
        let source = graph.get_node(connection.from_node()).unwrap();
        let port = source.get_port(connection.from_port()).unwrap();
        match port.kind() {
            PortKind::Execution => {
                execution.entry(source.id()).or_default().push(connection);
            }
            PortKind::Data => {
                data.entry(connection.to_node())
                    .or_default()
                    .push(connection);
                connected_inputs.insert((connection.to_node(), connection.to_port()));
            }
        }
    }
    let (execution_nodes, execution_errors) = visit_nodes(roots, &execution, PortKind::Execution);
    errors.extend(execution_errors);
    let mut execution_ids: Vec<_> = execution_nodes.into_iter().collect();
    execution_ids.sort();
    let (reachable, data_errors) =
        visit_nodes(execution_ids.iter().copied(), &data, PortKind::Data);
    errors.extend(data_errors);
    let mut reachable_ids: Vec<_> = reachable.into_iter().collect();
    reachable_ids.sort();
    for id in &reachable_ids {
        let node = graph.get_node(*id).unwrap();
        errors.extend(validate_node(graph, node, board, &connected_inputs));
    }
    let setup_flow = setup.and_then(|root| ControlFlow::new(graph, root));
    let loop_flow = loop_entry.and_then(|root| ControlFlow::new(graph, root));
    if let Some(flow) = &setup_flow {
        for id in &flow.nodes {
            errors.extend(validate_data_order(graph, *id, &flow.before[id], &data));
        }
    }
    if let Some(flow) = &loop_flow {
        for id in &flow.nodes {
            let mut available = flow.before[id].clone();
            if let Some(setup) = &setup_flow {
                available.extend(&setup.completed);
            }
            errors.extend(validate_data_order(graph, *id, &available, &data));
        }
    }
    let mut unique = Vec::new();
    for error in errors {
        if !unique.contains(&error) {
            unique.push(error);
        }
    }
    if !unique.is_empty() {
        return Err(unique);
    }
    Ok(ValidationResult {
        setup,
        loop_entry,
        nodes: reachable_ids,
    })
}
