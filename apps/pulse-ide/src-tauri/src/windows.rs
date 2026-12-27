use crate::{
    graph::GraphState,
    tasks::{TaskKind, TaskState},
};
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder, WindowEvent};

fn open_owned_window(app: &AppHandle, label: &str, title: &str, height: f64) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(label) {
        window.show().map_err(|error| error.to_string())?;
        return window.set_focus().map_err(|error| error.to_string());
    }
    let parent = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window is unavailable".to_owned())?;
    let window = WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::App(format!("index.html?window={label}").into()),
    )
    .title(title)
    .inner_size(560.0, height)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .skip_taskbar(true)
    .theme(Some(Theme::Dark))
    .center()
    .visible(false)
    .parent(&parent)
    .map_err(|error| error.to_string())?
    .build()
    .map_err(|error| error.to_string())?;
    let owner = parent.clone();
    let app = app.clone();
    let closed_label = label.to_owned();
    window.on_window_event(move |event| {
        if closed_label == "project-preparation"
            && let WindowEvent::CloseRequested { api, .. } = event
        {
            let state = app.state::<TaskState>();
            if state.snapshot().ok().flatten().is_some_and(|snapshot| {
                snapshot.kind == TaskKind::Preparation && snapshot.running()
            }) {
                api.prevent_close();
                let _ = state.cancel(&app, None, true, TaskKind::Preparation);
            }
        }
        if matches!(event, WindowEvent::Destroyed) {
            if closed_label == "project-preparation" {
                let _ = app
                    .state::<TaskState>()
                    .cancel(&app, None, false, TaskKind::Preparation);
            }
            let other_open = ["new-project", "project-preparation"]
                .iter()
                .any(|label| *label != closed_label && app.get_webview_window(label).is_some());
            if !other_open {
                let _ = owner.set_enabled(true);
                let _ = owner.set_focus();
            }
        }
    });
    if let Err(error) = parent.set_enabled(false) {
        let _ = window.destroy();
        return Err(error.to_string());
    }
    if let Err(error) = window.show().and_then(|_| window.set_focus()) {
        let another_modal = ["new-project", "project-preparation"].iter().any(|other| {
            *other != label && parent.app_handle().get_webview_window(other).is_some()
        });
        if !another_modal {
            let _ = parent.set_enabled(true);
        }
        let _ = window.destroy();
        return Err(error.to_string());
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn open_new_project_window(app: AppHandle) -> Result<(), String> {
    open_owned_window(&app, "new-project", "New Project", 490.0)
}

#[tauri::command]
pub(crate) async fn open_project_preparation_window(app: AppHandle) -> Result<(), String> {
    app.state::<GraphState>().project_context()?;
    if app.get_webview_window("project-preparation").is_none() {
        let state = app.state::<TaskState>();
        let mut job = state
            .current
            .lock()
            .map_err(|_| "Preparation state is unavailable".to_owned())?;
        if job
            .as_ref()
            .is_some_and(|job| job.snapshot.running() && job.snapshot.kind == TaskKind::Build)
        {
            return Err("Wait for the build to finish or cancel it first".to_owned());
        }
        if job.as_ref().is_some_and(|job| !job.snapshot.running()) {
            *job = None;
        }
    }
    open_owned_window(&app, "project-preparation", "Preparing Project", 430.0)
}
