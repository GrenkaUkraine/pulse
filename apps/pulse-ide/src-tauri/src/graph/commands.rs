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
pub(crate) fn apply_graph_action(
    action: GraphAction,
    state: State<'_, GraphState>,
    app: tauri::AppHandle,
) -> Result<GraphSnapshot, String> {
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
    let changed = previous_baud_rate != editor.graph.project().resolved_serial_baud_rate();
    let snapshot = GraphSnapshot::from(&*editor);
    drop(editor);
    if changed {
        serial.stop(&app)?;
    }
    Ok(snapshot)
}
