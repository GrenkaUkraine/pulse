use super::{GraphAction, GraphSnapshot, GraphState};
use crate::project::events::{ProjectEvent, ProjectEvents};
use pulse_core::{
    graph::RoutineUsage,
    project::{ProjectFolder, ProjectFolderSection},
};
use tauri::{Manager, State, WebviewWindow};
use uuid::Uuid;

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

#[tauri::command]
pub(crate) fn get_routine_usage(
    state: State<'_, GraphState>,
    graph_id: Uuid,
    id: Uuid,
) -> Result<RoutineUsage, String> {
    let editor = state
        .0
        .lock()
        .map_err(|_| "Graph state is unavailable".to_owned())?;
    if editor.graph.id() != graph_id {
        return Err("The active project has changed".to_owned());
    }
    editor
        .graph
        .routine_usage(id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) fn open_routine(
    state: State<'_, GraphState>,
    graph_id: Uuid,
    id: Option<Uuid>,
) -> Result<GraphSnapshot, String> {
    let mut editor = state
        .0
        .lock()
        .map_err(|_| "Graph state is unavailable".to_owned())?;
    if editor.graph.id() != graph_id
        || id.is_some_and(|id| {
            editor.graph.routine(id).is_none_or(|routine| {
                routine.signature.is_event() && !routine.signature.processes_event()
            })
        })
    {
        return Err("The project graph is unavailable".to_owned());
    }
    editor.active_routine = id;
    Ok(GraphSnapshot::from(&*editor))
}

#[tauri::command]
pub(crate) async fn create_project_item(
    window: WebviewWindow,
    graph_id: Uuid,
    section: ProjectFolderSection,
    folder_id: Option<Uuid>,
    name: String,
    mode_enabled: Option<bool>,
) -> Result<(), String> {
    let create_folder = match (window.label(), section) {
        ("new-function", ProjectFolderSection::Functions)
        | ("new-event", ProjectFolderSection::Events) => false,
        ("new-folder", _) => true,
        _ => return Err("Creation window is unavailable".to_owned()),
    };
    window
        .set_closable(false)
        .map_err(|error| error.to_string())?;
    let app = window.app_handle().clone();
    let handle = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let state = handle.state::<GraphState>();
        let mut editor = state
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if editor.graph.id() != graph_id {
            return Err("The active project has changed".to_owned());
        }
        if create_folder {
            editor.apply(GraphAction::AddProjectFolder {
                folder: ProjectFolder {
                    id: Uuid::new_v4(),
                    section,
                    parent_id: folder_id,
                    name,
                },
            })?;
        } else {
            editor.create_empty_routine(section, folder_id, name, mode_enabled.unwrap_or(false))?;
        }
        state.sync_recovery(&editor);
        Ok(())
    })
    .await;
    let _ = window.set_closable(true);
    result.map_err(|error| error.to_string())??;
    app.state::<ProjectEvents>()
        .send(ProjectEvent::ContentsChanged);
    Ok(())
}
