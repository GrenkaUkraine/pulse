use super::{GraphAction, state::EditorState};
use pulse_core::{
    graph::{EventProcessing, Graph, Routine, RoutinePortNode, RoutineSignature},
    node::NodePosition,
    project::ProjectFolderSection,
};
use pulse_nodes::routines::definition;
use uuid::Uuid;

impl EditorState {
    pub(super) fn create_empty_routine(
        &mut self,
        section: ProjectFolderSection,
        folder_id: Option<Uuid>,
        name: String,
        mode_enabled: bool,
    ) -> Result<(), String> {
        let id = Uuid::new_v4();
        let is_event = section == ProjectFolderSection::Events;
        self.apply(GraphAction::CreateRoutine {
            signature: RoutineSignature {
                id,
                name,
                section,
                folder_id,
                parameters: Vec::new(),
                outputs: Vec::new(),
                execution: !is_event && mode_enabled,
                event_processing: (is_event && mode_enabled).then_some(EventProcessing {
                    enabled: true,
                    payload: Vec::new(),
                }),
            },
        })?;
        self.active_routine = (!is_event || mode_enabled).then_some(id);
        Ok(())
    }
}

pub(super) fn create(project: &mut Graph, mut signature: RoutineSignature) -> Result<(), String> {
    project
        .validate_routine_signature(&mut signature)
        .map_err(|error| error.to_string())?;
    let mut graph = Graph::with_board(&signature.name, project.project().board_id())
        .map_err(|error| error.to_string())?
        .with_id(signature.id);
    add_boundaries(&mut graph, &signature)?;
    project
        .add_routine(Routine { signature, graph })
        .map_err(|error| error.to_string())
}

fn add_boundaries(graph: &mut Graph, signature: &RoutineSignature) -> Result<(), String> {
    let roles = signature.boundary_roles().chain(
        signature
            .event_processing
            .is_some()
            .then_some(RoutinePortNode::Emit),
    );
    for (role, x) in roles.zip([30.0, 420.0]) {
        let node = definition(signature, role)
            .instantiate(NodePosition { x, y: 80.0 })
            .map_err(|error| error.to_string())?;
        graph.add_node(node).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub(super) fn update(project: &mut Graph, mut signature: RoutineSignature) -> Result<(), String> {
    project
        .validate_routine_signature(&mut signature)
        .map_err(|error| error.to_string())?;
    let existing = project
        .routine(signature.id)
        .ok_or("Routine does not exist")?;
    if existing.signature.section != signature.section {
        return Err("A routine cannot change between a function and an event".to_owned());
    }
    let add_processor =
        existing.signature.event_processing.is_none() && signature.event_processing.is_some();
    if existing.signature.event_processing.is_some() && signature.event_processing.is_none() {
        return Err("Turn off event processing to keep its graph as a draft".to_owned());
    }
    update_nodes(project, &signature)?;
    let ids: Vec<_> = project
        .routines()
        .iter()
        .map(|routine| routine.signature.id)
        .collect();
    for id in ids {
        let routine = project.routine_mut(id).expect("known routine");
        update_nodes(&mut routine.graph, &signature)?;
    }
    let routine = project.routine_mut(signature.id).expect("known routine");
    routine
        .graph
        .set_project_name(signature.name.clone())
        .map_err(|error| error.to_string())?;
    if add_processor {
        add_boundaries(&mut routine.graph, &signature)?;
    }
    routine.signature = signature;
    Ok(())
}

fn update_nodes(graph: &mut Graph, signature: &RoutineSignature) -> Result<(), String> {
    let nodes: Vec<_> = graph
        .nodes()
        .filter_map(|node| {
            let (role, id) = RoutinePortNode::parse(node.node_type())?;
            (id == signature.id).then_some((node.clone(), role))
        })
        .collect();
    for (old, role) in nodes {
        if role == RoutinePortNode::Call && !signature.is_callable() {
            return Err("Remove call nodes before making the function uncallable".to_owned());
        }
        let mut node = definition(signature, role)
            .instantiate(old.position().clone())
            .map_err(|error| error.to_string())?
            .with_id(old.id());
        for edge in graph.get_node_connections(old.id()) {
            let port = if edge.from_node() == old.id() {
                edge.from_port()
            } else {
                edge.to_port()
            };
            if node.get_port(port) != old.get_port(port) {
                return Err(
                    "Disconnect the affected ports before changing their types or removing them"
                        .to_owned(),
                );
            }
        }
        node.set_label(old.label().map(str::to_owned))
            .map_err(|error| error.to_string())?;
        node.set_enabled(old.enabled());
        for (port, value) in old.values() {
            if node.get_port(port) == old.get_port(port) {
                node.set_value(port, value.clone())
                    .map_err(|error| error.to_string())?;
            }
        }
        graph
            .replace_node(node)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
