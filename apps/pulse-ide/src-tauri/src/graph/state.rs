use super::GraphSnapshot;
use pulse_core::{board::BoardDefinition, graph::Graph};
use std::{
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
        editor.saved = graph.clone();
        editor.graph = graph;
        editor.project_path = Some(path);
        editor.undo.clear();
        editor.redo.clear();
        Ok(())
    }

    pub(crate) fn open_project(&self, path: &Path) -> Result<GraphSnapshot, String> {
        let (graph, path) = crate::project::open(path)?;
        let mut editor = self
            .0
            .lock()
            .map_err(|_| "Graph state is unavailable".to_owned())?;
        editor.saved = graph.clone();
        editor.graph = graph;
        editor.project_path = Some(path);
        editor.undo.clear();
        editor.redo.clear();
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
    pub(super) undo: VecDeque<Graph>,
    pub(super) redo: Vec<Graph>,
}

impl Default for EditorState {
    fn default() -> Self {
        let graph = Graph::new("Untitled").expect("valid graph name");
        Self {
            saved: graph.clone(),
            graph,
            project_path: None,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }
}

impl Default for GraphState {
    fn default() -> Self {
        Self(Mutex::new(EditorState::default()))
    }
}
