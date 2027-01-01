use super::Graph;
use crate::{
    error::Error,
    project::{ProjectFolderSection, ProjectSettings},
    variable::{Variable, VariableType},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoutinePortNode {
    Call,
    Inputs,
    Return,
    On,
    Emit,
}

impl RoutinePortNode {
    pub fn type_id(self, id: Uuid) -> String {
        let kind = match self {
            Self::Call => "call",
            Self::Inputs => "inputs",
            Self::Return => "return",
            Self::On => "on",
            Self::Emit => "emit",
        };
        format!("routine.{kind}.{id}")
    }

    pub fn parse(type_id: &str) -> Option<(Self, Uuid)> {
        let (kind, id) = type_id.strip_prefix("routine.")?.split_once('.')?;
        let kind = match kind {
            "call" => Self::Call,
            "inputs" => Self::Inputs,
            "return" => Self::Return,
            "on" => Self::On,
            "emit" => Self::Emit,
            _ => return None,
        };
        Some((kind, Uuid::parse_str(id).ok()?))
    }

    pub fn is_boundary(type_id: &str) -> bool {
        Self::parse(type_id).is_some_and(|(kind, _)| matches!(kind, Self::Inputs | Self::Return))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoutineParameter {
    pub id: Uuid,
    pub name: String,
    pub data_type: VariableType,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventProcessing {
    pub enabled: bool,
    pub payload: Vec<RoutineParameter>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoutineSignature {
    pub id: Uuid,
    pub name: String,
    pub folder_id: Option<Uuid>,
    pub parameters: Vec<RoutineParameter>,
    pub section: ProjectFolderSection,
    pub outputs: Vec<RoutineParameter>,
    #[serde(default)]
    pub execution: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_processing: Option<EventProcessing>,
}

impl RoutineSignature {
    pub fn is_event(&self) -> bool {
        self.section == ProjectFolderSection::Events
    }

    pub fn is_callable(&self) -> bool {
        self.is_event() || self.execution || !self.outputs.is_empty()
    }

    pub fn processes_event(&self) -> bool {
        self.event_processing
            .as_ref()
            .is_some_and(|processing| processing.enabled)
    }

    pub fn event_payload(&self) -> &[RoutineParameter] {
        match &self.event_processing {
            Some(processing) if processing.enabled => &processing.payload,
            _ => &self.parameters,
        }
    }

    pub fn boundary_roles(&self) -> impl Iterator<Item = RoutinePortNode> {
        let needs_inputs = !self.is_event() || self.event_processing.is_some();
        needs_inputs
            .then_some(RoutinePortNode::Inputs)
            .into_iter()
            .chain((!self.is_event()).then_some(RoutinePortNode::Return))
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Routine {
    pub signature: RoutineSignature,
    pub graph: Graph,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoutineUsage {
    pub call_nodes: usize,
    pub wires: usize,
    pub handler_nodes: usize,
}

impl Graph {
    pub fn routines(&self) -> &[Routine] {
        &self.routines
    }

    pub fn routine(&self, id: Uuid) -> Option<&Routine> {
        self.routines
            .iter()
            .find(|routine| routine.signature.id == id)
    }

    pub fn routine_for_event_entry(&self, type_id: &str) -> Option<&Routine> {
        let (role, id) = RoutinePortNode::parse(type_id)?;
        if role != RoutinePortNode::On {
            return None;
        }
        self.routine(id)
            .filter(|routine| routine.signature.is_event())
    }

    pub fn routine_mut(&mut self, id: Uuid) -> Option<&mut Routine> {
        self.routines
            .iter_mut()
            .find(|routine| routine.signature.id == id)
    }

    pub fn validate_routine_signature(
        &self,
        signature: &mut RoutineSignature,
    ) -> Result<(), Error> {
        signature.name = signature.name.trim().to_owned();
        let (kind, section) = if signature.is_event() {
            if signature.execution {
                return Err(Error::InvalidRoutine(
                    "Events always have execution ports".to_owned(),
                ));
            }
            if !signature.outputs.is_empty() {
                return Err(Error::InvalidRoutine(
                    "Events cannot return a value".to_owned(),
                ));
            }
            ("Event", "Events")
        } else {
            if signature.event_processing.is_some() {
                return Err(Error::InvalidRoutine(
                    "Only events can have an event processor".to_owned(),
                ));
            }
            ("Function", "Functions")
        };
        if signature.name.is_empty() {
            return Err(Error::Empty(format!("{kind} name")));
        }
        if self.routines.iter().any(|routine| {
            routine.signature.id != signature.id
                && routine.signature.section == signature.section
                && routine.signature.name == signature.name
        }) {
            return Err(Error::InvalidRoutine(format!(
                "{kind} name is already in use"
            )));
        }
        if let Some(folder_id) = signature.folder_id
            && !self
                .project
                .folders()
                .iter()
                .any(|folder| folder.id == folder_id && folder.section == signature.section)
        {
            return Err(Error::InvalidRoutine(format!(
                "Choose a folder in {section}"
            )));
        }
        let mut ids = HashSet::new();
        for (pins, kind) in [
            (&mut signature.parameters, "Input"),
            (&mut signature.outputs, "Output"),
        ] {
            let mut names = HashSet::new();
            for pin in pins {
                pin.name = pin.name.trim().to_owned();
                if pin.name.is_empty() {
                    return Err(Error::Empty(format!("{kind} name")));
                }
                if !ids.insert(pin.id) || !names.insert(pin.name.clone()) {
                    return Err(Error::InvalidRoutine(format!(
                        "{kind} names and pin IDs must be unique"
                    )));
                }
            }
        }
        if let Some(processing) = &mut signature.event_processing {
            let mut names = HashSet::new();
            let mut payload_ids = HashSet::new();
            for pin in &mut processing.payload {
                pin.name = pin.name.trim().to_owned();
                if pin.name.is_empty()
                    || !names.insert(pin.name.clone())
                    || !payload_ids.insert(pin.id)
                {
                    return Err(Error::InvalidRoutine(
                        "Payload names and pin IDs must be nonempty and unique".to_owned(),
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn routine_usage(&self, id: Uuid) -> Result<RoutineUsage, Error> {
        let routine = self
            .routine(id)
            .ok_or_else(|| Error::InvalidRoutine("Routine does not exist".to_owned()))?;
        let type_id = RoutinePortNode::Call.type_id(id);
        let handler_type = RoutinePortNode::On.type_id(id);
        let graphs = std::iter::once(self).chain(
            self.routines
                .iter()
                .filter(|routine| routine.signature.id != id)
                .map(|routine| &routine.graph),
        );
        let mut usage = RoutineUsage::default();
        for graph in graphs {
            let mut calls: HashSet<_> = graph.nodes_of_type(&type_id).collect();
            usage.call_nodes += calls.len();
            if routine.signature.is_event() && graph.id() == self.id() {
                let handlers: Vec<_> = graph.nodes_of_type(&handler_type).collect();
                usage.handler_nodes += handlers.len();
                calls.extend(handlers);
            }
            if !calls.is_empty() {
                usage.wires += graph
                    .connections()
                    .filter(|edge| {
                        calls.contains(&edge.from_node()) || calls.contains(&edge.to_node())
                    })
                    .count();
            }
        }
        Ok(usage)
    }

    pub fn remove_routine(&mut self, id: Uuid, expected: RoutineUsage) -> Result<(), Error> {
        if self.routine_usage(id)? != expected {
            return Err(Error::InvalidRoutine(
                "Routine usage changed. Review the updated counts before deleting".to_owned(),
            ));
        }
        if expected.handler_nodes > 0 {
            self.remove_nodes_of_type(&RoutinePortNode::On.type_id(id));
        }
        self.routines.retain(|routine| routine.signature.id != id);
        let type_id = RoutinePortNode::Call.type_id(id);
        self.remove_nodes_of_type(&type_id);
        for routine in &mut self.routines {
            routine.graph.remove_nodes_of_type(&type_id);
        }
        Ok(())
    }

    fn nodes_of_type<'a>(&'a self, type_id: &'a str) -> impl Iterator<Item = Uuid> + 'a {
        self.nodes()
            .filter(move |node| node.node_type() == type_id)
            .map(crate::node::Node::id)
    }

    fn remove_nodes_of_type(&mut self, type_id: &str) {
        let ids: Vec<_> = self.nodes_of_type(type_id).collect();
        for id in ids {
            self.remove_node(id);
        }
    }

    pub fn sync_routine_context(&mut self) -> Result<(), Error> {
        for routine in &mut self.routines {
            routine
                .graph
                .inherit_project_context(&self.project, &self.variables)?;
        }
        Ok(())
    }

    pub fn inherit_project_context(
        &mut self,
        settings: &ProjectSettings,
        variables: &[Variable],
    ) -> Result<(), Error> {
        self.project = settings.clone();
        let removed: Vec<_> = self
            .variables
            .iter()
            .filter(|old| !variables.iter().any(|variable| old.id() == variable.id()))
            .map(Variable::id)
            .collect();
        for id in removed {
            self.remove_variable(id)?;
        }
        for variable in variables {
            match self.variable(variable.id()) {
                Some(old) if old != variable => self.update_variable(variable.clone())?,
                None => self.add_variable(variable.clone())?,
                _ => {}
            }
        }
        Ok(())
    }

    pub fn add_routine(&mut self, mut routine: Routine) -> Result<(), Error> {
        if self.routine(routine.signature.id).is_some() || routine.signature.id == self.id {
            return Err(Error::DuplicateId(routine.signature.id.to_string()));
        }
        self.validate_routine_signature(&mut routine.signature)?;
        if routine.graph.id() != routine.signature.id || !routine.graph.routines().is_empty() {
            return Err(Error::InvalidRoutine("Invalid routine graph".to_owned()));
        }
        if routine.signature.is_event()
            && routine.signature.event_processing.is_none()
            && (routine.graph.count_nodes() > 0 || !routine.graph.comments().is_empty())
        {
            return Err(Error::InvalidRoutine(
                "Event handlers belong to Main Graph".to_owned(),
            ));
        }
        routine
            .graph
            .inherit_project_context(&self.project, &self.variables)?;
        if routine.signature.is_event() {
            self.routines.push(routine);
        } else {
            let index = self
                .routines
                .partition_point(|item| !item.signature.is_event());
            self.routines.insert(index, routine);
        }
        Ok(())
    }
}
