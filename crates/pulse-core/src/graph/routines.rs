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
}

impl RoutinePortNode {
    pub fn type_id(self, id: Uuid) -> String {
        let kind = match self {
            Self::Call => "call",
            Self::Inputs => "inputs",
            Self::Return => "return",
        };
        format!("routine.{kind}.{id}")
    }

    pub fn parse(type_id: &str) -> Option<(Self, Uuid)> {
        let (kind, id) = type_id.strip_prefix("routine.")?.split_once('.')?;
        let kind = match kind {
            "call" => Self::Call,
            "inputs" => Self::Inputs,
            "return" => Self::Return,
            _ => return None,
        };
        Some((kind, Uuid::parse_str(id).ok()?))
    }

    pub fn is_boundary(type_id: &str) -> bool {
        Self::parse(type_id).is_some_and(|(kind, _)| kind != Self::Call)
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
pub struct RoutineSignature {
    pub id: Uuid,
    pub name: String,
    pub folder_id: Option<Uuid>,
    pub parameters: Vec<RoutineParameter>,
    pub section: ProjectFolderSection,
    pub outputs: Vec<RoutineParameter>,
}

impl RoutineSignature {
    pub fn is_event(&self) -> bool {
        self.section == ProjectFolderSection::Events
    }

    pub fn is_callable(&self) -> bool {
        self.is_event() || !self.outputs.is_empty()
    }

    pub fn boundary_roles(&self) -> impl Iterator<Item = RoutinePortNode> {
        std::iter::once(RoutinePortNode::Inputs)
            .chain((!self.is_event()).then_some(RoutinePortNode::Return))
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Routine {
    pub signature: RoutineSignature,
    pub graph: Graph,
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
            if !signature.outputs.is_empty() {
                return Err(Error::InvalidRoutine(
                    "Events cannot return a value".to_owned(),
                ));
            }
            ("Event", "Events")
        } else {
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
        Ok(())
    }

    pub fn sync_event_context(&mut self) -> Result<(), Error> {
        for routine in &mut self.routines {
            if routine.signature.is_event() {
                routine
                    .graph
                    .inherit_event_context(&self.project, &self.variables)?;
            }
        }
        Ok(())
    }

    pub fn inherit_event_context(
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
        if routine.signature.is_event() {
            routine
                .graph
                .inherit_event_context(&self.project, &self.variables)?;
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
