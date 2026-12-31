use super::ProjectSettings;
use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectFolderSection {
    Functions,
    Events,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectFolder {
    pub id: Uuid,
    pub section: ProjectFolderSection,
    pub parent_id: Option<Uuid>,
    pub name: String,
}

pub(super) fn validate(folders: &[ProjectFolder]) -> Result<(), Error> {
    let mut by_id = HashMap::new();
    let mut names = HashSet::new();
    for folder in folders {
        if by_id.insert(folder.id, folder).is_some() {
            return Err(Error::DuplicateId(folder.id.to_string()));
        }
        let name = folder.name.trim();
        if name.is_empty() {
            return Err(Error::Empty("Folder name".to_owned()));
        }
        if !names.insert((folder.section, folder.parent_id, name)) {
            return Err(Error::InvalidProjectFolder(
                "A folder with this name already exists in this location".to_owned(),
            ));
        }
    }
    for folder in folders {
        if let Some(parent_id) = folder.parent_id
            && by_id
                .get(&parent_id)
                .is_none_or(|parent| parent.section != folder.section)
        {
            return Err(Error::InvalidProjectFolder(
                "The parent folder must exist in the same section".to_owned(),
            ));
        }
    }
    let mut checked = HashSet::new();
    for folder in folders {
        let mut path = HashSet::new();
        let mut next = Some(folder.id);
        while let Some(id) = next {
            if checked.contains(&id) {
                break;
            }
            if !path.insert(id) {
                return Err(Error::InvalidProjectFolder(
                    "A folder cannot contain itself".to_owned(),
                ));
            }
            next = by_id[&id].parent_id;
        }
        checked.extend(path);
    }
    Ok(())
}

impl ProjectSettings {
    pub fn folders(&self) -> &[ProjectFolder] {
        &self.folders
    }

    pub(crate) fn set_folders(&mut self, mut folders: Vec<ProjectFolder>) -> Result<(), Error> {
        for folder in &mut folders {
            folder.name = folder.name.trim().to_owned();
        }
        validate(&folders)?;
        self.folders = folders;
        Ok(())
    }

    pub(crate) fn add_folder(&mut self, folder: ProjectFolder) -> Result<(), Error> {
        let mut folders = self.folders.clone();
        folders.push(folder);
        self.set_folders(folders)
    }

    pub(crate) fn update_folder(
        &mut self,
        id: Uuid,
        update: impl FnOnce(&mut ProjectFolder),
    ) -> Result<(), Error> {
        let mut folders = self.folders.clone();
        let folder = folders
            .iter_mut()
            .find(|folder| folder.id == id)
            .ok_or_else(|| Error::InvalidProjectFolder("Folder does not exist".to_owned()))?;
        update(folder);
        self.set_folders(folders)
    }
}
