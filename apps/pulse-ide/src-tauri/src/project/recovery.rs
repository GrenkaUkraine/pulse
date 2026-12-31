use super::{file::ProjectFile, write_atomic};
use crate::graph::{GraphSnapshot, GraphState};
use pulse_core::graph::Graph;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
    time::SystemTime,
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub(crate) struct RecoveryStore {
    directory: PathBuf,
    _lock: File,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RecoveryFile {
    original_path: Option<PathBuf>,
    project: ProjectFile,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecoveryInfo {
    id: Uuid,
    name: String,
    original_path: Option<PathBuf>,
}

impl RecoveryStore {
    pub(crate) fn new(directory: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("session.lock"))
            .map_err(|error| error.to_string())?;
        lock.try_lock().map_err(|error| error.to_string())?;
        Ok(Self {
            directory,
            _lock: lock,
        })
    }

    fn path(&self, id: Uuid) -> PathBuf {
        self.directory.join(format!("{id}.json"))
    }

    pub(crate) fn write(
        &self,
        id: Uuid,
        graph: &Graph,
        original_path: Option<&Path>,
    ) -> Result<(), String> {
        let draft = RecoveryFile {
            original_path: original_path.map(Path::to_path_buf),
            project: ProjectFile::from(graph),
        };
        let data = serde_json::to_vec(&draft).map_err(|error| error.to_string())?;
        write_atomic(&self.path(id), &data)
    }

    pub(crate) fn remove(&self, id: Uuid) -> Result<(), String> {
        match fs::remove_file(self.path(id)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }

    pub(crate) fn read(&self, id: Uuid) -> Result<(Graph, Option<PathBuf>), String> {
        let data = fs::read(self.path(id)).map_err(|error| error.to_string())?;
        let draft: RecoveryFile =
            serde_json::from_slice(&data).map_err(|error| error.to_string())?;
        Ok((draft.project.into_graph()?, draft.original_path))
    }

    pub(crate) fn latest(&self) -> Result<Option<RecoveryInfo>, String> {
        let entries = fs::read_dir(&self.directory).map_err(|error| error.to_string())?;
        let mut candidates: Vec<_> = entries
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let path = entry.path();
                if path.extension()?.to_str()? != "json" {
                    return None;
                }
                let id = Uuid::parse_str(path.file_stem()?.to_str()?).ok()?;
                let modified = entry
                    .metadata()
                    .ok()?
                    .modified()
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                Some((modified, id))
            })
            .collect();
        candidates.sort_unstable_by(|left, right| right.cmp(left));
        for (_, id) in candidates {
            match self.read(id) {
                Ok((graph, original_path)) => {
                    if let Some(path) = &original_path
                        && super::open(path).is_ok_and(|(saved, _)| saved == graph)
                    {
                        self.remove(id)?;
                        continue;
                    }
                    return Ok(Some(RecoveryInfo {
                        id,
                        name: graph.name().to_owned(),
                        original_path,
                    }));
                }
                Err(error) => eprintln!("Cannot read recovery draft {id}: {error}"),
            }
        }
        Ok(None)
    }
}

#[tauri::command]
pub(crate) async fn get_recovery_draft(app: AppHandle) -> Result<Option<RecoveryInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<GraphState>().recovery_draft())
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn restore_recovery_draft(
    app: AppHandle,
    id: Uuid,
) -> Result<GraphSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<GraphState>().restore_recovery_draft(id)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn discard_recovery_draft(app: AppHandle, id: Uuid) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<GraphState>().discard_recovery_draft(id)
    })
    .await
    .map_err(|error| error.to_string())?
}
