use super::{GraphAction, actions::apply_edit, state::EditorState};

impl EditorState {
    pub(super) fn apply(&mut self, action: GraphAction) -> Result<(), String> {
        match action {
            GraphAction::Undo => {
                if let Some(previous) = self.undo.pop_back() {
                    let current = std::mem::replace(&mut self.graph, previous);
                    self.redo.push(current);
                }
            }
            GraphAction::Redo => {
                if let Some(next) = self.redo.pop() {
                    let current = std::mem::replace(&mut self.graph, next);
                    self.undo.push_back(current);
                }
            }
            action => {
                let previous = self.graph.clone();
                if let Err(error) = apply_edit(&mut self.graph, action) {
                    self.graph = previous;
                    return Err(error);
                }
                if self.graph != previous {
                    self.undo.push_back(previous);
                    if self.undo.len() > 100 {
                        self.undo.pop_front();
                    }
                    self.redo.clear();
                }
            }
        }
        Ok(())
    }
}
