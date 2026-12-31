use super::{GraphSnapshot, history::HistoryEntry};
use crate::{
    diagnostics::{self, Diagnostic},
    project::recovery::{RecoveryInfo, RecoveryStore},
};
use pulse_core::{board::BoardDefinition, graph::Graph};
use std::{
    cell::OnceCell,
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::Mutex,
};
use uuid::Uuid;

pub(crate) struct GraphState(pub(super) Mutex<EditorState>, Option<RecoveryStore>);

impl GraphState {
    pub(crate) fn with_recovery(recovery: Option<RecoveryStore>) -> Self {
        Self(Mutex::new(EditorState::default()), recovery)
    }

    pub(crate) fn recovery_draft(&self) -> Result<Option<RecoveryInfo>, String> {
        match &self.1 {
            Some(store) => store.latest(),
            None => Ok(None),
        }
    }

    pub(crate) fn restore_recovery_draft(&self, id: Uuid) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if editor.project_path.is_some() || editor.graph != editor.saved {
            return Err("A project is already open".to_owned());
        }
        let (graph, _) = self
            .1
            .as_ref()
            .ok_or_else(|| "Recovery is unavailable".to_owned())?
            .read(id)?;
        let mut recovered = EditorState::new(graph.with_id(Uuid::new_v4()), None);
        recovered.saved = editor.saved.clone();
        recovered.recovery_id = id;
        *editor = recovered;
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn discard_recovery_draft(&self, id: Uuid) -> Result<(), String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if id == editor.recovery_id {
            return Err("Cannot discard an active recovery draft".to_owned());
        }
        match &self.1 {
            Some(store) => store.remove(id),
            None => Ok(()),
        }
    }

    pub(super) fn sync_recovery(&self, editor: &EditorState) {
        if let Some(store) = &self.1 {
            let result = if editor.graph == editor.saved {
                store.remove(editor.recovery_id)
            } else {
                store.write(
                    editor.recovery_id,
                    &editor.graph,
                    editor.project_path.as_deref(),
                )
            };
            if let Err(error) = result {
                eprintln!("Cannot update recovery draft: {error}");
            }
        }
    }

    fn clear_recovery(&self, editor: &EditorState) {
        if let Some(store) = &self.1
            && let Err(error) = store.remove(editor.recovery_id)
        {
            eprintln!("Cannot clear recovery draft: {error}");
        }
    }

    pub(crate) fn clear_current_recovery(&self) {
        if let Ok(editor) = self.0.lock() {
            self.clear_recovery(&editor);
        }
    }

    pub(crate) fn create_project(
        &self,
        name: &str,
        location: &Path,
        board_id: &str,
    ) -> Result<(), String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        let (graph, path) = crate::project::create(name, location, board_id)?;
        self.clear_recovery(&editor);
        *editor = EditorState::new(graph, Some(path));
        Ok(())
    }

    pub(crate) fn open_project(&self, path: &Path) -> Result<GraphSnapshot, String> {
        let (graph, path) = crate::project::open(path)?;
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        self.clear_recovery(&editor);
        *editor = EditorState::new(graph, Some(path));
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn save_project(
        &self,
        graph_id: Uuid,
        path: Option<PathBuf>,
    ) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if editor.graph.id() != graph_id {
            return Err("The active project has changed".to_owned());
        }
        let path = path
            .or_else(|| editor.project_path.clone())
            .ok_or_else(|| "Choose a project file before saving".to_owned())?;
        crate::project::save(&editor.graph, &path)?;
        let path = std::fs::canonicalize(&path).map_err(|error| error.to_string())?;
        editor.project_path = Some(path);
        editor.saved = editor.graph.clone();
        self.clear_recovery(&editor);
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn close_project(&self) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        self.clear_recovery(&editor);
        *editor = EditorState::default();
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn graph_for_preview(&self, graph_id: Uuid) -> Result<Graph, String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        if editor.graph.id() != graph_id {
            return Err("The active project has changed".to_owned());
        }
        Ok(editor.graph.clone())
    }

    pub(crate) fn project_context(&self) -> Result<(Graph, PathBuf), String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        let path = editor
            .project_path
            .clone()
            .ok_or_else(|| "Create or open a project first".to_owned())?;
        Ok((editor.graph.clone(), path))
    }

    pub(crate) fn board(&self) -> Result<&'static BoardDefinition, String> {
        let editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        editor
            .graph
            .project()
            .board()
            .ok_or_else(|| "Project board is unavailable".to_owned())
    }
}

pub(super) struct EditorState {
    pub(super) graph: Graph,
    pub(super) saved: Graph,
    pub(super) project_path: Option<PathBuf>,
    pub(super) active_routine: Option<Uuid>,
    pub(super) undo: VecDeque<HistoryEntry>,
    pub(super) redo: Vec<HistoryEntry>,
    diagnostics: OnceCell<Vec<Diagnostic>>,
    recovery_id: Uuid,
}

impl EditorState {
    fn new(graph: Graph, project_path: Option<PathBuf>) -> Self {
        Self {
            saved: graph.clone(),
            graph,
            project_path,
            active_routine: None,
            undo: VecDeque::new(),
            redo: Vec::new(),
            diagnostics: OnceCell::new(),
            recovery_id: Uuid::new_v4(),
        }
    }

    pub(super) fn diagnostics(&self) -> &[Diagnostic] {
        self.diagnostics
            .get_or_init(|| diagnostics::collect(&self.graph))
    }

    pub(super) fn invalidate_diagnostics(&mut self) {
        self.diagnostics.take();
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new(Graph::new("Untitled").expect("valid graph name"), None)
    }
}
