mod comments;
mod connections;
mod nodes;
mod routines;
mod serde;
mod variables;
mod wire_routes;

pub use comments::GraphComment;
pub use routines::{
    EventProcessing, Routine, RoutineParameter, RoutinePortNode, RoutineSignature, RoutineUsage,
};

use crate::{
    connection::Connection,
    error::Error,
    node::Node,
    non_empty_string::NonEmptyString,
    project::{PinMode, ProjectFolder, ProjectSettings},
    variable::Variable,
};
use ::serde::Serialize;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Graph {
    id: Uuid,
    name: NonEmptyString,
    project: ProjectSettings,
    variables: Vec<Variable>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    routines: Vec<Routine>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    comments: Vec<GraphComment>,
    nodes: HashMap<Uuid, Node>,
    connections: HashMap<Uuid, Connection>,
    connection_order: Vec<Uuid>,
}

impl Graph {
    pub fn new(name: impl Into<String>) -> Result<Self, Error> {
        Ok(Self {
            id: Uuid::new_v4(),
            name: NonEmptyString::new(name, "graph name")?,
            project: ProjectSettings::default(),
            variables: Vec::new(),
            routines: Vec::new(),
            comments: Vec::new(),
            nodes: HashMap::new(),
            connections: HashMap::new(),
            connection_order: Vec::new(),
        })
    }

    pub fn with_board(name: impl Into<String>, board_id: &str) -> Result<Self, Error> {
        let mut graph = Self::new(name)?;
        graph.project = ProjectSettings::new(board_id)?;
        Ok(graph)
    }

    pub fn with_id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn project(&self) -> &ProjectSettings {
        &self.project
    }

    pub fn set_project_folders(&mut self, folders: Vec<ProjectFolder>) -> Result<(), Error> {
        self.project.set_folders(folders)
    }

    pub fn add_project_folder(&mut self, folder: ProjectFolder) -> Result<(), Error> {
        self.project.add_folder(folder)
    }

    pub fn rename_project_folder(&mut self, id: Uuid, name: String) -> Result<(), Error> {
        self.project.update_folder(id, |folder| folder.name = name)
    }

    pub fn move_project_folder(&mut self, id: Uuid, parent_id: Option<Uuid>) -> Result<(), Error> {
        self.project
            .update_folder(id, |folder| folder.parent_id = parent_id)
    }

    pub fn remove_project_folder(&mut self, id: Uuid) -> Result<(), Error> {
        let folders = self.project.folders();
        if folders.iter().any(|folder| folder.parent_id == Some(id))
            || self
                .routines
                .iter()
                .any(|routine| routine.signature.folder_id == Some(id))
        {
            return Err(Error::InvalidProjectFolder(
                "Only empty folders can be deleted".to_owned(),
            ));
        }
        if !folders.iter().any(|folder| folder.id == id) {
            return Err(Error::InvalidProjectFolder(
                "Folder does not exist".to_owned(),
            ));
        }
        let remaining = folders
            .iter()
            .filter(|folder| folder.id != id)
            .cloned()
            .collect();
        self.set_project_folders(remaining)
    }

    pub fn set_project_name(&mut self, name: String) -> Result<(), Error> {
        self.name = NonEmptyString::new(name, "project name")?;
        Ok(())
    }

    pub fn set_serial_baud_rate(&mut self, baud_rate: Option<u32>) -> Result<(), Error> {
        self.project.set_serial_baud_rate(baud_rate)
    }

    pub fn set_pin_name(&mut self, pin: &str, name: String) -> Result<(), Error> {
        self.project.set_pin_name(pin, name)
    }

    pub fn set_pin_mode(&mut self, pin: &str, mode: PinMode) -> Result<(), Error> {
        self.project.set_pin_mode(pin, mode)
    }

    pub fn name(&self) -> &str {
        self.name.as_str()
    }
}
