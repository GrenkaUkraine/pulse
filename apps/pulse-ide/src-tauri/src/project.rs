use crate::graph::{GraphConnection, GraphSnapshot, GraphState, NodeInstance};
use pulse_core::{graph::Graph, project::ProjectPin};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectFile<'a> {
    format_version: u32,
    name: &'a str,
    board_id: &'a str,
    pins: BTreeMap<&'a str, &'a ProjectPin>,
    graph: ProjectGraph,
}

#[derive(Serialize)]
struct ProjectGraph {
    id: Uuid,
    nodes: Vec<NodeInstance>,
    connections: Vec<GraphConnection>,
}

impl<'a> From<&'a Graph> for ProjectFile<'a> {
    fn from(graph: &'a Graph) -> Self {
        let snapshot = GraphSnapshot::from(graph);
        Self {
            format_version: 1,
            name: graph.name(),
            board_id: graph.project().board_id(),
            pins: graph.project().pins().collect(),
            graph: ProjectGraph {
                id: graph.id(),
                nodes: snapshot.nodes,
                connections: snapshot.edges,
            },
        }
    }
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
    let mut data =
        serde_json::to_vec_pretty(&ProjectFile::from(&graph)).map_err(|error| error.to_string())?;
    data.push(b'\n');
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
        handle
            .state::<GraphState>()
            .create_project(&name, &location, &board_id)
    })
    .await;
    let _ = window.set_closable(true);
    result.map_err(|error| error.to_string())??;
    if let Err(error) = app.emit_to("main", "project-opened", ()) {
        eprintln!("Failed to notify the editor about the project: {error}");
    }
    Ok(())
}
