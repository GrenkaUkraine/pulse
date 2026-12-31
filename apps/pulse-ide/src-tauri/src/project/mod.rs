pub(crate) mod events;
mod file;
pub(crate) mod recovery;

use crate::graph::{GraphSnapshot, GraphState};
use pulse_core::graph::Graph;
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub(crate) fn open(path: &Path) -> Result<(Graph, PathBuf), String> {
    if !path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pulse"))
    {
        return Err("Choose a .pulse project file".to_owned());
    }
    let path = fs::canonicalize(path).map_err(|error| format!("Cannot open project: {error}"))?;
    let data = fs::read(&path).map_err(|error| format!("Cannot read project: {error}"))?;
    Ok((file::deserialize(&data)?, path))
}

pub(crate) fn save(graph: &Graph, path: &Path) -> Result<(), String> {
    if !path.is_absolute()
        || !path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| value.eq_ignore_ascii_case("pulse"))
    {
        return Err("Choose an absolute .pulse project file path".to_owned());
    }
    let data = file::serialize(graph)?;
    write_atomic(path, &data)
}

pub(super) fn write_atomic(path: &Path, data: &[u8]) -> Result<(), String> {
    let directory = path
        .parent()
        .ok_or_else(|| "Project folder is unavailable".to_owned())?;
    let temporary = directory.join(format!(".pulse-{}.tmp", Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| format!("Cannot create temporary project file: {error}"))?;
    let result = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&temporary, path));
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Cannot save project: {error}"));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Project name cannot be empty".to_owned());
    }
    if name.ends_with('.')
        || name
            .chars()
            .any(|value| value.is_control() || "<>:\"/\\|?*".contains(value))
    {
        return Err("Project name contains invalid characters".to_owned());
    }
    let base = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim_end()
        .to_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
    {
        return Err("This project name is reserved by the operating system".to_owned());
    }
    Ok(())
}

pub(crate) fn create(
    name: &str,
    location: &Path,
    board_id: &str,
) -> Result<(Graph, PathBuf), String> {
    let name = name.trim();
    validate_name(name)?;
    if !location.is_absolute() {
        return Err("Choose an absolute project location".to_owned());
    }
    let graph = Graph::with_board(name, board_id).map_err(|error| error.to_string())?;
    let data = file::serialize(&graph)?;
    fs::create_dir_all(location)
        .map_err(|error| format!("Cannot create project location: {error}"))?;
    let directory = location.join(name);
    fs::create_dir(&directory).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            "A folder or file with this project name already exists. Choose another name."
                .to_owned()
        } else {
            format!("Cannot create project folder: {error}")
        }
    })?;
    let path = directory.join(format!("{name}.pulse"));
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_dir(&directory);
            return Err(format!("Cannot create project file: {error}"));
        }
    };
    if let Err(error) = file.write_all(&data).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_dir(&directory);
        return Err(format!("Cannot write project file: {error}"));
    }
    Ok((graph, path))
}

#[tauri::command]
pub(crate) async fn create_project(
    app: AppHandle,
    name: String,
    location: PathBuf,
    board_id: String,
) -> Result<(), String> {
    let window = app
        .get_webview_window("new-project")
        .ok_or_else(|| "New Project window is unavailable".to_owned())?;
    window
        .set_closable(false)
        .map_err(|error| error.to_string())?;
    let handle = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let serial = handle.state::<crate::serial_monitor::SerialMonitorState>();
        let _control = serial.lock()?;
        handle
            .state::<GraphState>()
            .create_project(&name, &location, &board_id)?;
        serial.reset(&handle)
    })
    .await;
    let _ = window.set_closable(true);
    result.map_err(|error| error.to_string())??;
    app.state::<events::ProjectEvents>()
        .send(events::ProjectEvent::Opened);
    Ok(())
}

#[tauri::command]
pub(crate) async fn save_project(
    app: AppHandle,
    graph_id: Uuid,
    path: Option<PathBuf>,
) -> Result<GraphSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<GraphState>().save_project(graph_id, path)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn open_project(app: AppHandle, path: PathBuf) -> Result<GraphSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let serial = app.state::<crate::serial_monitor::SerialMonitorState>();
        let _control = serial.lock()?;
        let snapshot = app.state::<GraphState>().open_project(&path)?;
        serial.reset(&app)?;
        Ok(snapshot)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn close_project(app: AppHandle) -> Result<GraphSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let serial = app.state::<crate::serial_monitor::SerialMonitorState>();
        let _control = serial.lock()?;
        let snapshot = app.state::<GraphState>().close_project()?;
        serial.reset(&app)?;
        Ok(snapshot)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn preview_project_files(
    app: AppHandle,
    graph_id: Uuid,
) -> Result<BTreeMap<String, String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let graph = app.state::<GraphState>().graph_for_preview(graph_id)?;
        pulse_platformio::render_project_files(&graph)
    })
    .await
    .map_err(|error| error.to_string())?
}
