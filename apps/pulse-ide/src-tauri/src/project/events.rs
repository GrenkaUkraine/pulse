use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, ipc::Channel};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ProjectEvent {
    Opened,
    ContentsChanged,
    CloseRequested,
}

#[derive(Default)]
pub(crate) struct ProjectEvents(Mutex<Option<Channel<ProjectEvent>>>);

impl ProjectEvents {
    pub fn send(&self, event: ProjectEvent) {
        let channel = self.0.lock().ok().and_then(|channel| channel.clone());
        if let Some(channel) = channel
            && let Err(error) = channel.send(event)
        {
            eprintln!("Failed to send project event: {error}");
        }
    }
}

#[tauri::command]
pub(crate) fn watch_project_events(
    app: AppHandle,
    on_event: Channel<ProjectEvent>,
) -> Result<(), String> {
    *app.state::<ProjectEvents>()
        .0
        .lock()
        .map_err(|_| "Project events are unavailable".to_owned())? = Some(on_event);
    Ok(())
}

#[tauri::command]
pub(crate) fn unwatch_project_events(app: AppHandle, channel_id: u32) -> Result<(), String> {
    let state = app.state::<ProjectEvents>();
    let mut subscription = state
        .0
        .lock()
        .map_err(|_| "Project events are unavailable".to_owned())?;
    if subscription
        .as_ref()
        .is_some_and(|channel| channel.id() == channel_id)
    {
        subscription.take();
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn close_main_window(app: AppHandle) -> Result<(), String> {
    if crate::windows::OWNED_WINDOWS
        .iter()
        .any(|label| app.get_webview_window(label).is_some())
    {
        return Err("Close the project dialog before exiting".to_owned());
    }
    app.get_webview_window("main")
        .ok_or_else(|| "Main window is unavailable".to_owned())?
        .destroy()
        .map_err(|error| error.to_string())?;
    app.state::<crate::graph::GraphState>()
        .clear_current_recovery();
    Ok(())
}
