use super::{GraphSnapshot, history::HistoryEntry};
use crate::diagnostics::{self, Diagnostic};
use pulse_core::{board::BoardDefinition, graph::Graph};
use std::{
    cell::OnceCell,
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::Mutex,
};
use uuid::Uuid;

pub(crate) struct GraphState(pub(super) Mutex<EditorState>);

impl GraphState {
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
        *editor = EditorState::new(graph, Some(path));
        Ok(())
    }

    pub(crate) fn open_project(&self, path: &Path) -> Result<GraphSnapshot, String> {
        let (graph, path) = crate::project::open(path)?;
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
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
        Ok(GraphSnapshot::from(&*editor))
    }

    pub(crate) fn close_project(&self) -> Result<GraphSnapshot, String> {
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        *editor = EditorState::default();
        Ok(GraphSnapshot::from(&*editor))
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
    pub(super) undo: VecDeque<HistoryEntry>,
    pub(super) redo: Vec<HistoryEntry>,
    diagnostics: OnceCell<Vec<Diagnostic>>,
}

impl EditorState {
    fn new(graph: Graph, project_path: Option<PathBuf>) -> Self {
        Self {
            saved: graph.clone(),
            graph,
            project_path,
            undo: VecDeque::new(),
            redo: Vec::new(),
            diagnostics: OnceCell::new(),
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

impl Default for GraphState {
    fn default() -> Self {
        Self(Mutex::new(EditorState::default()))
    }
}
