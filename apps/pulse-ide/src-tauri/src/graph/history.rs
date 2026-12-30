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
                if let Err(error) = apply_edit(&mut self.graph, action) {
                    self.graph = previous;
                    return Err(error);
                }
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
        if entry.affects_diagnostics {
            self.invalidate_diagnostics();
        }
    }
}
