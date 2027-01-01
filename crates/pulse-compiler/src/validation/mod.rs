mod flow;
mod nodes;
mod pins;

use self::{
    flow::{find_entry, validate_data_order, visit_nodes},
    nodes::validate_node,
};
use crate::{
    Registry,
    analysis::{Analysis, Connections, NodeModels},
    control_flow::ControlFlow,
    error::Error,
};
use pulse_codegen::model::EntryTarget;
use pulse_core::{graph::Graph, port::PortKind};
use std::collections::BTreeMap;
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
    let analysis = analyze(graph, pulse_nodes::registry::standard())?;
    Ok(ValidationResult {
        setup: analysis.setup_flow.map(|flow| flow.root),
        loop_entry: analysis.loop_flow.map(|flow| flow.root),
        nodes: analysis.definitions.into_keys().collect(),
    })
}

pub(crate) fn analyze<'a>(
    graph: &'a Graph,
    registry: &Registry,
) -> Result<Analysis<'a>, Vec<Error>> {
    analyze_execution(
        graph,
        graph,
        registry,
        EntryTarget::Setup,
        Some(EntryTarget::Loop),
        None,
    )
}

pub(crate) fn analyze_event<'a>(
    project: &'a Graph,
    registry: &Registry,
    entry: Uuid,
) -> Result<Analysis<'a>, Vec<Error>> {
    analyze_execution(
        project,
        project,
        registry,
        EntryTarget::Event,
        None,
        Some(entry),
    )
}

pub(crate) fn analyze_execution<'a>(
    graph: &'a Graph,
    project: &Graph,
    registry: &Registry,
    first: EntryTarget,
    second: Option<EntryTarget>,
    first_node: Option<Uuid>,
) -> Result<Analysis<'a>, Vec<Error>> {
    let board = graph
        .project()
        .board()
        .ok_or_else(|| vec![Error::UnknownBoard(graph.project().board_id().to_owned())])?;
    let models = NodeModels::new(graph, project, registry);
    let mut errors = Vec::new();
    let mut roots: Vec<_> = first_node.into_iter().collect();
    let mut entry = |target| match find_entry(&models.lowered, target) {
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
    let setup = first_node.or_else(|| entry(first));
    let loop_entry = second.and_then(entry);
    let connections = Connections::new(graph);
    let (execution_nodes, execution_errors) =
        visit_nodes(roots, &connections.execution, PortKind::Execution);
    errors.extend(execution_errors);
    let mut execution_ids: Vec<_> = execution_nodes.into_iter().collect();
    execution_ids.sort();
    let (reachable, data_errors) = visit_nodes(
        execution_ids.iter().copied(),
        &connections.data,
        PortKind::Data,
    );
    errors.extend(data_errors);
    let mut reachable_ids: Vec<_> = reachable.into_iter().collect();
    reachable_ids.sort();
    let mut definitions = BTreeMap::new();
    for id in reachable_ids {
        let node = graph.get_node(id).unwrap();
        match models.resolve(node) {
            Ok(definition) => {
                errors.extend(validate_node(
                    graph,
                    node,
                    board,
                    &definition,
                    &connections,
                    &models,
                ));
                definitions.insert(id, definition);
            }
            Err(error) => errors.push(error),
        }
    }
    let flow = |root| ControlFlow::new(root, &connections.execution, &models.lowered);
    let setup_flow = setup.and_then(flow);
    let loop_flow = loop_entry.and_then(flow);
    if let Some(flow) = &setup_flow {
        for id in &flow.nodes {
            errors.extend(validate_data_order(
                graph,
                *id,
                &flow.before[id],
                &connections.data,
            ));
        }
    }
    if let Some(flow) = &loop_flow {
        for id in &flow.nodes {
            let mut available = flow.before[id].clone();
            if let Some(setup) = &setup_flow {
                available.extend(&setup.completed);
            }
            errors.extend(validate_data_order(
                graph,
                *id,
                &available,
                &connections.data,
            ));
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
    let lowered = models
        .into_reachable(&definitions)
        .map_err(|error| vec![error])?;
    Ok(Analysis {
        graph,
        board,
        definitions,
        lowered,
        connections,
        setup_flow,
        loop_flow,
        retain_expressions: false,
    })
}

pub(crate) fn analyze_function<'a>(
    routine: &'a pulse_core::graph::Routine,
    project: &Graph,
    registry: &Registry,
    result: Uuid,
) -> Result<Analysis<'a>, Vec<Error>> {
    let graph = &routine.graph;
    let board = graph
        .project()
        .board()
        .ok_or_else(|| vec![Error::UnknownBoard(graph.project().board_id().to_owned())])?;
    let models = NodeModels::new(graph, project, registry);
    let connections = Connections::new(graph);
    let (reachable, mut errors) = visit_nodes([result], &connections.data, PortKind::Data);
    let mut definitions = BTreeMap::new();
    for id in reachable {
        let node = graph.get_node(id).expect("reachable function node");
        match models.resolve(node) {
            Ok(definition) => {
                match models.lowered.get(&id) {
                    Some(pulse_codegen::model::LoweredNode::Expression { expression, .. })
                        if !expression.has_io() && node.variable_id().is_none() => {}
                    Some(
                        pulse_codegen::model::LoweredNode::Boundary
                        | pulse_codegen::model::LoweredNode::RoutineCall { .. },
                    ) => {}
                    _ => errors.push(Error::InvalidCodegen {
                        node_id: id,
                        message: "Value functions can only use value nodes and their parameters"
                            .to_owned(),
                    }),
                }
                errors.extend(validate_node(
                    graph,
                    node,
                    board,
                    &definition,
                    &connections,
                    &models,
                ));
                definitions.insert(id, definition);
            }
            Err(error) => errors.push(error),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let lowered = models
        .into_reachable(&definitions)
        .map_err(|error| vec![error])?;
    Ok(Analysis {
        graph,
        board,
        definitions,
        lowered,
        connections,
        setup_flow: None,
        loop_flow: None,
        retain_expressions: true,
    })
}
