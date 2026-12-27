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
pub(crate) enum TaskKind {
    Preparation,
    Build,
    Upload,
}

impl TaskKind {
    pub fn is_output(self) -> bool {
        matches!(self, Self::Build | Self::Upload)
    }

    fn destination(self) -> (&'static str, &'static str) {
        match self {
            Self::Preparation => ("project-preparation", "preparation-updated"),
            Self::Build | Self::Upload => ("main", "build-updated"),
        }
    }
}

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TaskStatus {
    Running,
    Cancelling,
    Ready,
    Failed,
    Cancelled,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TaskSnapshot {
    pub run_id: Uuid,
    pub kind: TaskKind,
    pub graph_id: Uuid,
    pub project_path: PathBuf,
    pub project_name: String,
    pub upload_port: Option<String>,
    pub sequence: u64,
    pub generation: u64,
    pub status: TaskStatus,
    pub stage: String,
    pub message: String,
    pub logs: VecDeque<String>,
}

impl TaskSnapshot {
    pub fn running(&self) -> bool {
        matches!(self.status, TaskStatus::Running | TaskStatus::Cancelling)
    }
}

pub(crate) struct Job {
    pub snapshot: TaskSnapshot,
    pub cancel: CancellationToken,
    pub close_when_finished: bool,
    pub last_emit: Instant,
}

#[derive(Default)]
pub(crate) struct TaskState {
    pub current: Mutex<Option<Job>>,
    last_build: Mutex<Option<TaskSnapshot>>,
}

impl TaskState {
    pub fn snapshot(&self) -> Result<Option<TaskSnapshot>, String> {
        Ok(self
            .current
            .lock()
            .map_err(|_| "Task state is unavailable".to_owned())?
            .as_ref()
            .map(|job| job.snapshot.clone()))
    }

    pub fn build_snapshot(&self) -> Result<Option<TaskSnapshot>, String> {
        if let Some(snapshot) = self
            .snapshot()?
            .filter(|snapshot| snapshot.kind.is_output())
        {
            return Ok(Some(snapshot));
        }
        Ok(self
            .last_build
            .lock()
            .map_err(|_| "Build state is unavailable".to_owned())?
            .clone())
    }

    pub fn cancel(
        &self,
        app: &AppHandle,
        run_id: Option<Uuid>,
        close: bool,
        kind: TaskKind,
    ) -> Result<(), String> {
        let snapshot = {
            let mut state = self
                .current
                .lock()
                .map_err(|_| "Task state is unavailable".to_owned())?;
            let Some(job) = state.as_mut() else {
                return Ok(());
            };
            if job.snapshot.kind != kind
                || run_id.is_some_and(|id| id != job.snapshot.run_id)
                || !job.snapshot.running()
            {
                return Ok(());
            }
            job.cancel.cancel();
            job.close_when_finished |= close;
            job.snapshot.status = TaskStatus::Cancelling;
            job.snapshot.message = match kind {
                TaskKind::Build => "Stopping build...",
                TaskKind::Upload => "Stopping upload...",
                TaskKind::Preparation => "Stopping preparation...",
            }
            .to_owned();
            job.snapshot.sequence += 1;
            job.snapshot.clone()
        };
        let (target, event) = snapshot.kind.destination();
        let _ = app.emit_to(target, event, snapshot);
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
        let state = self.app.state::<TaskState>();
        let Ok(mut state) = state.current.lock() else {
            return;
        };
        let Some(job) = state
            .as_mut()
            .filter(|job| job.snapshot.run_id == self.run_id)
        else {
            return;
        };
        if let Some((stage, message)) = stage
            && job.snapshot.status != TaskStatus::Cancelling
        {
            job.snapshot.stage = stage.to_owned();
            job.snapshot.message = message.to_owned();
        }
        if let Some(line) = log {
            job.snapshot.logs.push_back(line);
            while job.snapshot.logs.len()
                > if job.snapshot.kind.is_output() {
                    2000
                } else {
                    400
                }
            {
                job.snapshot.logs.pop_front();
            }
        }
        job.snapshot.sequence += 1;
        if force || job.last_emit.elapsed() >= Duration::from_millis(100) {
            job.last_emit = Instant::now();
            let snapshot = job.snapshot.clone();
            drop(state);
            let (target, event) = snapshot.kind.destination();
            let _ = self.app.emit_to(target, event, snapshot);
        }
    }

    pub fn finish(&self, result: Result<(), String>) {
        let state = self.app.state::<TaskState>();
        let Ok(mut state) = state.current.lock() else {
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
                TaskStatus::Cancelled,
                match job.snapshot.kind {
                    TaskKind::Build => "Build cancelled.",
                    TaskKind::Upload => "Upload cancelled.",
                    TaskKind::Preparation => "Preparation cancelled. Your project has been kept.",
                }
                .to_owned(),
            ),
            Ok(()) => (
                TaskStatus::Ready,
                match job.snapshot.kind {
                    TaskKind::Build => "Build succeeded.",
                    TaskKind::Upload => "Upload succeeded.",
                    TaskKind::Preparation => "Project environment is ready.",
                }
                .to_owned(),
            ),
            Err(error) => (TaskStatus::Failed, error),
        };
        job.snapshot.status = status;
        job.snapshot.stage = "Finished".to_owned();
        job.snapshot.message = message.clone();
        job.snapshot.logs.push_back(message);
        job.snapshot.sequence += 1;
        let snapshot = job.snapshot.clone();
        let close = job.close_when_finished;
        if snapshot.kind.is_output()
            && let Ok(mut last) = self.app.state::<TaskState>().last_build.lock()
        {
            *last = Some(snapshot.clone());
        }
        drop(state);
        let (target, event) = snapshot.kind.destination();
        let _ = self.app.emit_to(target, event, snapshot);
        if close && let Some(window) = self.app.get_webview_window("project-preparation") {
            let _ = window.destroy();
        }
    }
}
