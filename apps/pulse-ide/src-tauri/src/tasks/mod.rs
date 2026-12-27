mod state;

use crate::graph::GraphState;
use pulse_platformio::CancellationToken;
use state::{Job, Task, TaskStatus};
pub(crate) use state::{TaskKind, TaskSnapshot, TaskState};
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

static GENERATION: AtomicU64 = AtomicU64::new(1);

#[tauri::command]
pub(crate) fn get_preparation_state(app: AppHandle) -> Result<Option<TaskSnapshot>, String> {
    Ok(app
        .state::<TaskState>()
        .snapshot()?
        .filter(|snapshot| snapshot.kind == TaskKind::Preparation))
}

#[tauri::command]
pub(crate) fn get_build_state(app: AppHandle) -> Result<Option<TaskSnapshot>, String> {
    app.state::<TaskState>().build_snapshot()
}

#[tauri::command]
pub(crate) fn cancel_project_preparation(app: AppHandle, run_id: Uuid) -> Result<(), String> {
    app.state::<TaskState>()
        .cancel(&app, Some(run_id), false, TaskKind::Preparation)
}

#[tauri::command]
pub(crate) fn cancel_project_build(app: AppHandle, run_id: Uuid) -> Result<(), String> {
    let state = app.state::<TaskState>();
    if let Some(snapshot) = state
        .snapshot()?
        .filter(|snapshot| snapshot.run_id == run_id && snapshot.kind.is_output())
    {
        state.cancel(&app, Some(run_id), false, snapshot.kind)?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn start_project_preparation(
    app: AppHandle,
    retry: bool,
) -> Result<TaskSnapshot, String> {
    if app.get_webview_window("project-preparation").is_none() {
        return Err("Preparation window is unavailable".to_owned());
    }
    start(app, TaskKind::Preparation, retry, None, None)
}

#[tauri::command]
pub(crate) async fn start_project_build(
    app: AppHandle,
    graph_id: Uuid,
) -> Result<TaskSnapshot, String> {
    if app.get_webview_window("project-preparation").is_some() {
        return Err("Close the project preparation window before building".to_owned());
    }
    start(app, TaskKind::Build, true, Some(graph_id), None)
}

#[tauri::command]
pub(crate) async fn start_project_upload(
    app: AppHandle,
    graph_id: Uuid,
    port: String,
) -> Result<TaskSnapshot, String> {
    if app.get_webview_window("project-preparation").is_some() {
        return Err("Close the project preparation window before uploading".to_owned());
    }
    if port.trim().is_empty() {
        return Err("Select an upload port first".to_owned());
    }
    start(app, TaskKind::Upload, true, Some(graph_id), Some(port))
}

fn start(
    app: AppHandle,
    kind: TaskKind,
    retry: bool,
    graph_id: Option<Uuid>,
    upload_port: Option<String>,
) -> Result<TaskSnapshot, String> {
    let serial = app.state::<crate::serial_monitor::SerialMonitorState>();
    let _control = if kind == TaskKind::Upload {
        Some(serial.lock()?)
    } else {
        None
    };
    let (graph, project_path) = app.state::<GraphState>().project_context()?;
    if graph_id.is_some_and(|id| id != graph.id()) {
        return Err("The active project has changed".to_owned());
    }
    if kind.is_output() && !pulse_compiler::diagnostics::check(&graph).is_empty() {
        return Err("Fix graph errors before building or uploading".to_owned());
    }
    let cache_root = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("toolchain");
    let task;
    let snapshot;
    {
        let state = app.state::<TaskState>();
        let mut state = state
            .current
            .lock()
            .map_err(|_| "Task state is unavailable".to_owned())?;
        if let Some(job) = state.as_ref() {
            let same = job.snapshot.kind == kind
                && job.snapshot.graph_id == graph.id()
                && job.snapshot.project_path == project_path
                && job.snapshot.upload_port == upload_port;
            if job.snapshot.running() {
                if same {
                    return Ok(job.snapshot.clone());
                }
                return Err("Another toolchain task is already running".to_owned());
            }
            if same && !retry {
                return Ok(job.snapshot.clone());
            }
        }
        let run_id = Uuid::new_v4();
        let cancel = CancellationToken::default();
        snapshot = TaskSnapshot {
            run_id,
            kind,
            graph_id: graph.id(),
            project_path: project_path.clone(),
            project_name: graph.name().to_owned(),
            upload_port: upload_port.clone(),
            sequence: 0,
            generation: GENERATION.fetch_add(1, Ordering::Relaxed),
            status: TaskStatus::Running,
            stage: "Starting".to_owned(),
            message: match kind {
                TaskKind::Build => "Starting build...",
                TaskKind::Upload => "Starting upload...",
                TaskKind::Preparation => "Preparing project...",
            }
            .to_owned(),
            logs: VecDeque::new(),
        };
        *state = Some(Job {
            snapshot: snapshot.clone(),
            cancel: cancel.clone(),
            close_when_finished: false,
            last_emit: Instant::now(),
        });
        task = Task {
            app: app.clone(),
            run_id,
            cancel,
        };
    }
    if kind == TaskKind::Preparation && app.get_webview_window("project-preparation").is_none() {
        task.cancel.cancel();
    }
    tauri::async_runtime::spawn(async move {
        let worker = task.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let cancel = worker.cancel.clone();
            if kind == TaskKind::Upload {
                let serial = worker
                    .app
                    .state::<crate::serial_monitor::SerialMonitorState>();
                let _control = serial.lock()?;
                serial.stop(&worker.app)?;
            }
            match kind {
                TaskKind::Upload => pulse_platformio::upload(
                    &graph,
                    &project_path,
                    &cache_root,
                    upload_port
                        .as_deref()
                        .ok_or_else(|| "Upload port is unavailable".to_owned())?,
                    cancel,
                    move |event| worker.progress(event),
                ),
                TaskKind::Preparation => pulse_platformio::prepare(
                    &graph,
                    &project_path,
                    &cache_root,
                    cancel,
                    move |event| worker.progress(event),
                ),
                TaskKind::Build => pulse_platformio::build(
                    &graph,
                    &project_path,
                    &cache_root,
                    cancel,
                    move |event| worker.progress(event),
                ),
            }
        })
        .await;
        task.finish(
            result
                .map_err(|error| error.to_string())
                .and_then(|result| result),
        );
    });
    Ok(snapshot)
}
