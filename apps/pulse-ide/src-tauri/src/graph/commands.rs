use super::{GraphAction, GraphSnapshot, GraphState};
use tauri::{Manager, State};

#[tauri::command]
pub(crate) fn get_graph(state: State<'_, GraphState>) -> Result<GraphSnapshot, String> {
    let graph = state
        .0
        .lock()
        .map_err(|_| "Graph state is unavailable".to_owned())?;
    Ok(GraphSnapshot::from(&*graph))
}

#[tauri::command]
pub(crate) async fn apply_graph_action(
    action: GraphAction,
    app: tauri::AppHandle,
) -> Result<GraphSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<GraphState>();
        let serial = app.state::<crate::serial_monitor::SerialMonitorState>();
        let _control = if matches!(
            action,
            GraphAction::SetSerialBaudRate { .. } | GraphAction::Undo | GraphAction::Redo
        ) {
            Some(serial.lock()?)
        } else {
            None
        };
        let mut editor = state
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        let previous_baud_rate = editor.graph.project().resolved_serial_baud_rate();
        editor.apply(action)?;
        state.sync_recovery(&editor);
        let changed = previous_baud_rate != editor.graph.project().resolved_serial_baud_rate();
        let snapshot = GraphSnapshot::from(&*editor);
        drop(editor);
        if changed {
            serial.stop(&app)?;
        }
        Ok(snapshot)
    })
    .await
    .map_err(|error| error.to_string())?
}
