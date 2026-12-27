mod catalog;
mod devices;
mod graph;
mod project;
mod serial_monitor;
mod tasks;
mod windows;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(graph::GraphState::default())
        .manage(tasks::TaskState::default())
        .manage(serial_monitor::SerialMonitorState::default())
        .invoke_handler(tauri::generate_handler![
            windows::open_new_project_window,
            windows::open_project_preparation_window,
            tasks::get_preparation_state,
            tasks::start_project_preparation,
            tasks::cancel_project_preparation,
            tasks::get_build_state,
            tasks::start_project_build,
            tasks::start_project_upload,
            devices::list_serial_ports,
            serial_monitor::get_serial_monitor_state,
            serial_monitor::start_serial_monitor,
            serial_monitor::stop_serial_monitor,
            serial_monitor::clear_serial_monitor,
            serial_monitor::send_serial_message,
            tasks::cancel_project_build,
            project::create_project,
            project::save_project,
            project::open_project,
            catalog::get_node_catalog,
            graph::get_graph,
            graph::apply_graph_action
        ])
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running Pulse IDE");
}
