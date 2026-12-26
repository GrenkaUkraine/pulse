use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindowBuilder, WindowEvent};

#[tauri::command]
pub(crate) async fn open_new_project_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("new-project") {
        window.show().map_err(|error| error.to_string())?;
        return window.set_focus().map_err(|error| error.to_string());
    }
    let parent = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window is unavailable".to_owned())?;
    let window = WebviewWindowBuilder::new(
        &app,
        "new-project",
        WebviewUrl::App("index.html?window=new-project".into()),
    )
    .title("New Project")
    .inner_size(560.0, 490.0)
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
    window.on_window_event(move |event| {
        if matches!(event, WindowEvent::Destroyed) {
            let _ = owner.set_enabled(true);
            let _ = owner.set_focus();
        }
    });
    if let Err(error) = parent.set_enabled(false) {
        let _ = window.destroy();
        return Err(error.to_string());
    }
    if let Err(error) = window.show().and_then(|_| window.set_focus()) {
        let _ = parent.set_enabled(true);
        let _ = window.destroy();
        return Err(error.to_string());
    }
    Ok(())
}
