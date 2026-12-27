use pulse_platformio::{CancellationToken, ProgressEvent};
use serde::Serialize;
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PreparationStatus {
    Running,
    Cancelling,
    Ready,
    Failed,
    Cancelled,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreparationSnapshot {
    pub run_id: Uuid,
    pub graph_id: Uuid,
    pub project_path: PathBuf,
    pub project_name: String,
    pub sequence: u64,
    pub generation: u64,
    pub status: PreparationStatus,
    pub stage: String,
    pub message: String,
    pub logs: VecDeque<String>,
}

impl PreparationSnapshot {
    pub fn running(&self) -> bool {
        matches!(
            self.status,
            PreparationStatus::Running | PreparationStatus::Cancelling
        )
    }
}

pub(crate) struct Job {
    pub snapshot: PreparationSnapshot,
    pub cancel: CancellationToken,
    pub close_when_finished: bool,
    pub last_emit: Instant,
}

#[derive(Default)]
pub(crate) struct PreparationState(pub Mutex<Option<Job>>);

impl PreparationState {
    pub fn snapshot(&self) -> Result<Option<PreparationSnapshot>, String> {
        Ok(self
            .0
            .lock()
            .map_err(|_| "Preparation state is unavailable".to_owned())?
            .as_ref()
            .map(|job| job.snapshot.clone()))
    }

    pub fn cancel(&self, app: &AppHandle, run_id: Option<Uuid>, close: bool) -> Result<(), String> {
        let snapshot = {
            let mut state = self
                .0
                .lock()
                .map_err(|_| "Preparation state is unavailable".to_owned())?;
            let Some(job) = state.as_mut() else {
                return Ok(());
            };
            if run_id.is_some_and(|id| id != job.snapshot.run_id) || !job.snapshot.running() {
                return Ok(());
            }
            job.cancel.cancel();
            job.close_when_finished |= close;
            job.snapshot.status = PreparationStatus::Cancelling;
            job.snapshot.message = "Stopping preparation...".to_owned();
            job.snapshot.sequence += 1;
            job.snapshot.clone()
        };
        let _ = app.emit_to("project-preparation", "preparation-updated", snapshot);
        Ok(())
    }
}

#[derive(Clone)]
pub(crate) struct Task {
    pub app: AppHandle,
    pub run_id: Uuid,
    pub cancel: CancellationToken,
}

impl Task {
    pub fn progress(&self, event: ProgressEvent) {
        match event {
            ProgressEvent::Stage { stage, message } => {
                self.update(Some((&stage, &message)), None, true)
            }
            ProgressEvent::Log(line) => self.update(None, Some(line), false),
        }
    }

    fn update(&self, stage: Option<(&str, &str)>, log: Option<String>, force: bool) {
        let state = self.app.state::<PreparationState>();
        let Ok(mut state) = state.0.lock() else {
            return;
        };
        let Some(job) = state
            .as_mut()
            .filter(|job| job.snapshot.run_id == self.run_id)
        else {
            return;
        };
        if let Some((stage, message)) = stage
            && job.snapshot.status != PreparationStatus::Cancelling
        {
            job.snapshot.stage = stage.to_owned();
            job.snapshot.message = message.to_owned();
        }
        if let Some(line) = log {
            job.snapshot.logs.push_back(line);
            while job.snapshot.logs.len() > 400 {
                job.snapshot.logs.pop_front();
            }
        }
        job.snapshot.sequence += 1;
        if force || job.last_emit.elapsed() >= Duration::from_millis(100) {
            job.last_emit = Instant::now();
            let snapshot = job.snapshot.clone();
            drop(state);
            let _ = self
                .app
                .emit_to("project-preparation", "preparation-updated", snapshot);
        }
    }

    pub fn finish(&self, result: Result<(), String>) {
        let state = self.app.state::<PreparationState>();
        let Ok(mut state) = state.0.lock() else {
            return;
        };
        let Some(job) = state
            .as_mut()
            .filter(|job| job.snapshot.run_id == self.run_id)
        else {
            return;
        };
        let cancelled = self.cancel.is_cancelled();
        let (status, message) = match result {
            _ if cancelled => (
                PreparationStatus::Cancelled,
                "Preparation cancelled. Your project has been kept.".to_owned(),
            ),
            Ok(()) => (
                PreparationStatus::Ready,
                "Project environment is ready.".to_owned(),
            ),
            Err(error) => (PreparationStatus::Failed, error),
        };
        job.snapshot.status = status;
        job.snapshot.stage = "Finished".to_owned();
        job.snapshot.message = message.clone();
        job.snapshot.logs.push_back(message);
        job.snapshot.sequence += 1;
        let snapshot = job.snapshot.clone();
        let close = job.close_when_finished;
        drop(state);
        let _ = self
            .app
            .emit_to("project-preparation", "preparation-updated", snapshot);
        if close && let Some(window) = self.app.get_webview_window("project-preparation") {
            let _ = window.destroy();
        }
    }
}
