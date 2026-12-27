mod state;

use crate::{
    graph::GraphState,
    tasks::{TaskKind, TaskState},
};
use pulse_platformio::{CancellationToken, SerialMonitor};
pub(crate) use state::{MonitorSnapshot, SerialMonitorState};
use state::{MonitorStatus, Worker};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[tauri::command]
pub(crate) fn get_serial_monitor_state(app: AppHandle) -> Result<MonitorSnapshot, String> {
    app.state::<SerialMonitorState>().snapshot()
}

#[tauri::command]
pub(crate) async fn start_serial_monitor(
    app: AppHandle,
    graph_id: Uuid,
    port: String,
) -> Result<MonitorSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || start(app, graph_id, port))
        .await
        .map_err(|error| error.to_string())?
}

fn start(app: AppHandle, graph_id: Uuid, port: String) -> Result<MonitorSnapshot, String> {
    let state = app.state::<SerialMonitorState>();
    let _control = state.lock()?;
    let (graph, _) = app.state::<GraphState>().project_context()?;
    if graph.id() != graph_id {
        return Err("The active project has changed".to_owned());
    }
    if app
        .state::<TaskState>()
        .snapshot()?
        .is_some_and(|task| task.kind == TaskKind::Upload && task.running())
    {
        return Err(
            "Wait for the upload to finish before connecting the serial monitor".to_owned(),
        );
    }
    let baud_rate = graph.project().resolved_serial_baud_rate();
    let current = state.snapshot()?;
    if current.graph_id == Some(graph_id)
        && current.port.as_deref() == Some(&port)
        && current.baud_rate == Some(baud_rate)
        && current.status != MonitorStatus::Disconnected
    {
        return Ok(current);
    }
    let current = state.stop(&app)?;
    let session_id = Uuid::new_v4();
    let cancel = CancellationToken::default();
    let token = cancel.clone();
    let handle = app.clone();
    let port_name = port.clone();
    let mut monitor = state
        .monitor
        .lock()
        .map_err(|_| "Serial monitor is unavailable".to_owned())?;
    monitor.snapshot = MonitorSnapshot {
        sequence: monitor.snapshot.sequence + 1,
        session_id: Some(session_id),
        graph_id: Some(graph_id),
        port: Some(port),
        baud_rate: Some(baud_rate),
        status: MonitorStatus::Connecting,
        text: if current.graph_id == Some(graph_id) {
            current.text
        } else {
            String::new()
        },
        error: None,
    };
    let worker = std::thread::Builder::new()
        .name("serial-monitor".to_owned())
        .spawn(move || {
            let state = handle.state::<SerialMonitorState>();
            let result = (|| {
                if token.is_cancelled() {
                    return Ok(());
                }
                let reader = SerialMonitor::open(&port_name, baud_rate)?;
                if !token.is_cancelled() {
                    state.update(&handle, Some(session_id), |snapshot| {
                        snapshot.status = MonitorStatus::Connected
                    });
                }
                reader.read(&token, |text| state.append(&handle, session_id, &text))
            })();
            state.update(&handle, Some(session_id), |snapshot| {
                snapshot.status = MonitorStatus::Disconnected;
                if !token.is_cancelled() {
                    snapshot.error = result.err();
                }
            });
        });
    match worker {
        Ok(handle) => monitor.worker = Some(Worker { cancel, handle }),
        Err(error) => {
            monitor.snapshot.status = MonitorStatus::Disconnected;
            monitor.snapshot.error = Some(format!("Cannot start serial monitor: {error}"));
        }
    }
    let snapshot = monitor.snapshot.clone();
    drop(monitor);
    state::emit(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
pub(crate) async fn stop_serial_monitor(
    app: AppHandle,
    session_id: Uuid,
) -> Result<MonitorSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<SerialMonitorState>();
        let _control = state.lock()?;
        if state.snapshot()?.session_id != Some(session_id) {
            return state.snapshot();
        }
        state.stop(&app)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) fn clear_serial_monitor(app: AppHandle) -> Result<MonitorSnapshot, String> {
    let state = app.state::<SerialMonitorState>();
    let current = state.snapshot()?;
    state.update(&app, current.session_id, |snapshot| snapshot.text.clear());
    state.snapshot()
}
