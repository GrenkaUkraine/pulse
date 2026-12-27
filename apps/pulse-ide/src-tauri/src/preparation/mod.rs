mod state;

use crate::graph::GraphState;
use pulse_platformio::CancellationToken;
use state::{Job, PreparationStatus, Task};
pub(crate) use state::{PreparationSnapshot, PreparationState};
use std::sync::atomic::{AtomicU64, Ordering};
use std::{collections::VecDeque, time::Instant};

static GENERATION: AtomicU64 = AtomicU64::new(1);
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[tauri::command]
pub(crate) fn get_preparation_state(app: AppHandle) -> Result<Option<PreparationSnapshot>, String> {
    app.state::<PreparationState>().snapshot()
}

#[tauri::command]
pub(crate) fn cancel_project_preparation(app: AppHandle, run_id: Uuid) -> Result<(), String> {
    app.state::<PreparationState>()
        .cancel(&app, Some(run_id), false)
}

#[tauri::command]
pub(crate) async fn start_project_preparation(
    app: AppHandle,
    retry: bool,
) -> Result<PreparationSnapshot, String> {
    if app.get_webview_window("project-preparation").is_none() {
        return Err("Preparation window is unavailable".to_owned());
    }
    let (graph, project_path) = app.state::<GraphState>().project_context()?;
    let cache_root = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("toolchain");
    let task;
    let snapshot;
    {
        let state = app.state::<PreparationState>();
        let mut state = state
            .0
            .lock()
            .map_err(|_| "Preparation state is unavailable".to_owned())?;
        if let Some(job) = state.as_ref() {
            let same =
                job.snapshot.graph_id == graph.id() && job.snapshot.project_path == project_path;
            if job.snapshot.running() {
                if same {
                    return Ok(job.snapshot.clone());
                }
                return Err("Another project is being prepared".to_owned());
            }
            if same && !retry {
                return Ok(job.snapshot.clone());
            }
        }
        let run_id = Uuid::new_v4();
        let cancel = CancellationToken::default();
        snapshot = PreparationSnapshot {
            run_id,
            graph_id: graph.id(),
            project_path: project_path.clone(),
            project_name: graph.name().to_owned(),
            sequence: 0,
            generation: GENERATION.fetch_add(1, Ordering::Relaxed),
            status: PreparationStatus::Running,
            stage: "Starting".to_owned(),
            message: "Preparing project...".to_owned(),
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
    if app.get_webview_window("project-preparation").is_none() {
        task.cancel.cancel();
    }
    tauri::async_runtime::spawn(async move {
        let worker = task.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            pulse_platformio::prepare(
                &graph,
                &project_path,
                &cache_root,
                worker.cancel.clone(),
                move |event| worker.progress(event),
            )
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
