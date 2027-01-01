use crate::{Registry, control_flow::ControlFlow, error::Error};
use pulse_codegen::model::LoweredNode;
use pulse_core::{
    board::BoardDefinition,
    connection::Connection,
    graph::{Graph, RoutinePortNode},
    node::Node,
    port::PortKind,
};
use pulse_nodes::{
    catalog,
    definition::{NodeDefinition, NodeKind},
};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

pub(crate) type Output = (Uuid, String);
pub(crate) type Inputs = HashMap<Output, Output>;

pub(crate) struct Analysis<'a> {
    pub graph: &'a Graph,
    pub board: &'a BoardDefinition,
    pub definitions: BTreeMap<Uuid, NodeDefinition>,
    pub lowered: BTreeMap<Uuid, LoweredNode>,
    pub connections: Connections<'a>,
    pub setup_flow: Option<ControlFlow>,
    pub loop_flow: Option<ControlFlow>,
    pub retain_expressions: bool,
}

#[derive(Default)]
pub(crate) struct Connections<'a> {
    pub execution: HashMap<Uuid, Vec<&'a Connection>>,
    pub data: HashMap<Uuid, Vec<&'a Connection>>,
    pub inputs: HashMap<(Uuid, &'a str), &'a Connection>,
}

impl<'a> Connections<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        let mut index = Self::default();
        for edge in graph.connections() {
            let source = graph.get_node(edge.from_node()).unwrap();
            match source.get_port(edge.from_port()).unwrap().kind() {
                PortKind::Execution => {
                    index.execution.entry(source.id()).or_default().push(edge);
                }
                PortKind::Data => {
                    index.data.entry(edge.to_node()).or_default().push(edge);
                    index
                        .inputs
                        .entry((edge.to_node(), edge.to_port()))
                        .or_insert(edge);
                }
            }
        }
        index
    }
}

pub(crate) struct NodeModels<'a> {
    definitions: HashMap<&'a str, Option<NodeDefinition>>,
    pub lowered: BTreeMap<Uuid, LoweredNode>,
    failures: Vec<(Uuid, NodeKind, String)>,
    missing_event_handlers: std::collections::HashSet<Uuid>,
}

impl<'a> NodeModels<'a> {
    pub fn new(graph: &'a Graph, project: &Graph, registry: &Registry) -> Self {
        let symbols = pulse_nodes::routines::RoutineSymbols::new(project);
        let mut definitions = HashMap::new();
        let mut lowered = BTreeMap::new();
        let mut failures = Vec::new();
        let handlers: std::collections::HashSet<_> = project
            .nodes()
            .filter_map(|node| {
                let (role, id) = RoutinePortNode::parse(node.node_type())?;
                (role == RoutinePortNode::On).then_some(id)
            })
            .collect();
        let missing_event_handlers = project
            .routines()
            .iter()
            .filter(|routine| {
                routine.signature.is_event() && !handlers.contains(&routine.signature.id)
            })
            .map(|routine| routine.signature.id)
            .collect();
        let mut nodes: Vec<_> = graph.nodes().collect();
        nodes.sort_by_key(|node| node.id());
        for node in nodes {
            let routine = RoutinePortNode::parse(node.node_type()).and_then(|(role, id)| {
                let routine = project.routine(id)?;
                ((role == RoutinePortNode::Call && routine.signature.is_callable())
                    || (routine.signature.is_event()
                        && role == RoutinePortNode::On
                        && graph.id() == project.id())
                    || (id == graph.id()
                        && (routine
                            .signature
                            .boundary_roles()
                            .any(|boundary| boundary == role)
                            || (role == RoutinePortNode::Emit
                                && routine.signature.event_processing.is_some()))))
                .then_some((role, routine))
            });
            let definition = definitions.entry(node.node_type()).or_insert_with(|| {
                routine
                    .map(|(role, routine)| {
                        pulse_nodes::routines::definition(&routine.signature, role)
                    })
                    .or_else(|| catalog::find(node.node_type()))
            });
            let Some(definition) = definition else {
                continue;
            };
            if let Some((role, routine)) = routine {
                lowered.insert(
                    node.id(),
                    pulse_nodes::routines::lower(&routine.signature, role, &symbols),
                );
                continue;
            }
            match definition.lower_with_registry(node.pin_groups(), registry) {
                Ok(model) => {
                    lowered.insert(node.id(), model);
                }
                Err(message) => {
                    failures.push((node.id(), definition.kind, message));
                }
            }
        }
        Self {
            definitions,
            lowered,
            failures,
            missing_event_handlers,
        }
    }

    pub fn needs_event_handler(&self, type_id: &str) -> bool {
        RoutinePortNode::parse(type_id).is_some_and(|(role, id)| {
            matches!(role, RoutinePortNode::Call | RoutinePortNode::Emit)
                && self.missing_event_handlers.contains(&id)
        })
    }

    pub fn definition(&self, node_type: &str) -> Option<&NodeDefinition> {
        self.definitions.get(node_type)?.as_ref()
    }

    pub fn resolve(&self, node: &Node) -> Result<NodeDefinition, Error> {
        let definition =
            self.definition(node.node_type())
                .ok_or_else(|| Error::UnknownNodeType {
                    node_id: node.id(),
                    node_type: node.node_type().to_owned(),
                })?;
        definition
            .resolve(node.pin_groups())
            .map_err(|message| Error::InvalidCodegen {
                node_id: node.id(),
                message,
            })
    }

    pub fn into_reachable(
        mut self,
        definitions: &BTreeMap<Uuid, NodeDefinition>,
    ) -> Result<BTreeMap<Uuid, LoweredNode>, Error> {
        // A missing entry provider must not turn the entire program into an empty graph.
        for (node_id, kind, message) in self.failures {
            if definitions.contains_key(&node_id) || matches!(kind, NodeKind::Event) {
                return Err(Error::InvalidCodegen { node_id, message });
            }
        }
        self.lowered.retain(|id, _| definitions.contains_key(id));
        Ok(self.lowered)
    }
}
