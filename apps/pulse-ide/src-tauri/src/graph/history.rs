use super::{GraphAction, actions::apply_edit, state::EditorState};
use pulse_core::graph::Graph;

pub(super) struct HistoryEntry {
    graph: Graph,
    affects_diagnostics: bool,
}

impl EditorState {
    pub(super) fn apply(&mut self, action: GraphAction) -> Result<(), String> {
        match action {
            GraphAction::Undo => {
                if let Some(mut entry) = self.undo.pop_back() {
                    self.restore(&mut entry);
                    self.redo.push(entry);
                }
            }
            GraphAction::Redo => {
                if let Some(mut entry) = self.redo.pop() {
                    self.restore(&mut entry);
                    self.undo.push_back(entry);
                }
            }
            action => {
                let affects_diagnostics = action.affects_diagnostics();
                let previous = self.graph.clone();
                let signatures: Vec<_> = self
                    .graph
                    .routines()
                    .iter()
                    .map(|routine| routine.signature.clone())
                    .collect();
                let project_edit = action.is_project_edit();
                let target = match self
                    .active_routine
                    .and_then(|id| self.graph.routine_mut(id))
                {
                    Some(routine) if !project_edit => &mut routine.graph,
                    _ => &mut self.graph,
                };
                let result = apply_edit(target, action, &signatures).and_then(|()| {
                    if project_edit {
                        self.graph
                            .sync_routine_context()
                            .map_err(|error| error.to_string())?;
                    }
                    Ok(())
                });
                if let Err(error) = result {
                    self.graph = previous;
                    return Err(error);
                }
                self.clear_missing_active_routine();
                if self.graph != previous {
                    if affects_diagnostics {
                        self.invalidate_diagnostics();
                    }
                    self.undo.push_back(HistoryEntry {
                        graph: previous,
                        affects_diagnostics,
                    });
                    if self.undo.len() > 100 {
                        self.undo.pop_front();
                    }
                    self.redo.clear();
                }
            }
        }
        Ok(())
    }

    fn restore(&mut self, entry: &mut HistoryEntry) {
        std::mem::swap(&mut self.graph, &mut entry.graph);
        self.clear_missing_active_routine();
        if entry.affects_diagnostics {
            self.invalidate_diagnostics();
        }
    }

    fn clear_missing_active_routine(&mut self) {
        if self.active_routine.is_some_and(|id| {
            self.graph
                .routine(id)
                .is_none_or(|r| r.signature.is_event() && !r.signature.processes_event())
        }) {
            self.active_routine = None;
        }
    }
}
