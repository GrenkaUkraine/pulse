mod catalog;
mod graph;
mod project;
mod windows;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(graph::GraphState::default())
        .invoke_handler(tauri::generate_handler![
            windows::open_new_project_window,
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
