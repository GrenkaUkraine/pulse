mod catalog;
mod devices;
mod diagnostics;
mod graph;
mod ipc_value;
mod project;
mod serial_monitor;
mod tasks;
mod windows;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            use tauri::Manager;
            let recovery = app
                .path()
                .app_local_data_dir()
                .map_err(|error| error.to_string())
                .and_then(|directory| {
                    project::recovery::RecoveryStore::new(directory.join("recovery"))
                })
                .map_err(|error| eprintln!("Project recovery is unavailable: {error}"))
                .ok();
            app.manage(graph::GraphState::with_recovery(recovery));
            Ok(())
        })
        .manage(project::events::ProjectEvents::default())
        .on_window_event(|window, event| {
            if window.label() == "main"
                && let tauri::WindowEvent::CloseRequested { api, .. } = event
            {
                api.prevent_close();
                use tauri::Manager;
                for label in windows::OWNED_WINDOWS {
                    if let Some(dialog) = window.app_handle().get_webview_window(label) {
                        let _ = dialog.set_focus();
                        return;
                    }
                }
                window
                    .app_handle()
                    .state::<project::events::ProjectEvents>()
                    .send(project::events::ProjectEvent::CloseRequested);
            }
        })
        .manage(tasks::TaskState::default())
        .manage(serial_monitor::SerialMonitorState::default())
        .invoke_handler(tauri::generate_handler![
            windows::open_new_project_window,
            windows::open_project_item_window,
            windows::open_project_preparation_window,
            tasks::get_preparation_state,
            tasks::start_project_preparation,
            tasks::cancel_project_preparation,
            tasks::get_build_state,
            tasks::start_project_build,
            tasks::start_project_upload,
            devices::list_serial_ports,
            serial_monitor::get_serial_monitor_state,
            serial_monitor::unwatch_serial_monitor,
            serial_monitor::start_serial_monitor,
            serial_monitor::stop_serial_monitor,
            serial_monitor::clear_serial_monitor,
            serial_monitor::send_serial_message,
            tasks::cancel_project_build,
            project::events::watch_project_events,
            project::events::unwatch_project_events,
            project::events::close_main_window,
            project::recovery::get_recovery_draft,
            project::recovery::restore_recovery_draft,
            project::recovery::discard_recovery_draft,
            project::close_project,
            project::create_project,
            project::save_project,
            project::open_project,
            project::preview_project_files,
            catalog::get_node_catalog,
            graph::get_graph,
            graph::get_routine_usage,
            graph::open_routine,
            graph::create_project_item,
            graph::apply_graph_action
        ])
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running Pulse IDE");
}
