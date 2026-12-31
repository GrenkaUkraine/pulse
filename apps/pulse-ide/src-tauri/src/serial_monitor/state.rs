use pulse_platformio::{CancellationToken, SerialMessage};
use serde::Serialize;
use std::{
    sync::{Mutex, MutexGuard, mpsc::SyncSender},
    thread::JoinHandle,
};
use tauri::{AppHandle, Manager, ipc::Channel};
use uuid::Uuid;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum MonitorStatus {
    #[default]
    Disconnected,
    Connecting,
    Connected,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MonitorSnapshot {
    pub sequence: u64,
    pub session_id: Option<Uuid>,
    pub graph_id: Option<Uuid>,
    pub port: Option<String>,
    pub baud_rate: Option<u32>,
    pub status: MonitorStatus,
    pub text: String,
    pub error: Option<String>,
}

pub(super) struct Worker {
    pub cancel: CancellationToken,
    pub handle: JoinHandle<()>,
    pub sender: SyncSender<SerialMessage>,
}

#[derive(Default)]
pub(super) struct Monitor {
    pub snapshot: MonitorSnapshot,
    pub worker: Option<Worker>,
}

#[derive(Default)]
pub(crate) struct SerialMonitorState {
    control: Mutex<()>,
    updates: Mutex<Option<Channel<MonitorSnapshot>>>,
    pub(super) monitor: Mutex<Monitor>,
}

impl SerialMonitorState {
    pub fn lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.control
            .lock()
            .map_err(|_| "Serial monitor is unavailable".to_owned())
    }

    pub fn subscribe(&self, updates: Channel<MonitorSnapshot>) -> Result<MonitorSnapshot, String> {
        *self
            .updates
            .lock()
            .map_err(|_| "Serial monitor updates are unavailable".to_owned())? = Some(updates);
        self.snapshot()
    }

    pub fn unsubscribe(&self, channel_id: u32) -> Result<(), String> {
        let mut updates = self
            .updates
            .lock()
            .map_err(|_| "Serial monitor updates are unavailable".to_owned())?;
        if updates
            .as_ref()
            .is_some_and(|channel| channel.id() == channel_id)
        {
            updates.take();
        }
        Ok(())
    }

    pub fn snapshot(&self) -> Result<MonitorSnapshot, String> {
        self.monitor
            .lock()
            .map(|state| state.snapshot.clone())
            .map_err(|_| "Serial monitor is unavailable".to_owned())
    }

    pub fn stop(&self, app: &AppHandle) -> Result<MonitorSnapshot, String> {
        let worker = self
            .monitor
            .lock()
            .map_err(|_| "Serial monitor is unavailable".to_owned())?
            .worker
            .take();
        if let Some(worker) = worker {
            worker.cancel.cancel();
            worker
                .handle
                .join()
                .map_err(|_| "Serial monitor worker stopped unexpectedly".to_owned())?;
        }
        let snapshot = self.snapshot()?;
        if snapshot.status != MonitorStatus::Disconnected {
            self.update(app, snapshot.session_id, |state| {
                state.status = MonitorStatus::Disconnected
            });
        }
        self.snapshot()
    }

    pub fn reset(&self, app: &AppHandle) -> Result<(), String> {
        self.stop(app)?;
        let mut monitor = self
            .monitor
            .lock()
            .map_err(|_| "Serial monitor is unavailable".to_owned())?;
        monitor.snapshot = MonitorSnapshot {
            sequence: monitor.snapshot.sequence + 1,
            ..MonitorSnapshot::default()
        };
        let snapshot = monitor.snapshot.clone();
        drop(monitor);
        emit(app, snapshot);
        Ok(())
    }

    pub(super) fn update(
        &self,
        app: &AppHandle,
        session_id: Option<Uuid>,
        change: impl FnOnce(&mut MonitorSnapshot),
    ) {
        let Ok(mut monitor) = self.monitor.lock() else {
            return;
        };
        if monitor.snapshot.session_id != session_id {
            return;
        }
        change(&mut monitor.snapshot);
        monitor.snapshot.sequence += 1;
        let snapshot = monitor.snapshot.clone();
        drop(monitor);
        emit(app, snapshot);
    }

    pub(super) fn append(&self, app: &AppHandle, session_id: Uuid, text: &str) {
        self.update(app, Some(session_id), |snapshot| {
            snapshot.text.push_str(text);
            if snapshot.text.len() > 65536 {
                let mut start = snapshot.text.len() - 65536;
                while !snapshot.text.is_char_boundary(start) {
                    start += 1;
                }
                snapshot.text.drain(..start);
            }
        });
    }
}

pub(super) fn emit(app: &AppHandle, snapshot: MonitorSnapshot) {
    let state = app.state::<SerialMonitorState>();
    let updates = state
        .updates
        .lock()
        .ok()
        .and_then(|updates| updates.clone());
    if let Some(updates) = updates
        && let Err(error) = updates.send(snapshot)
    {
        eprintln!("Failed to send serial monitor update: {error}");
    }
}
