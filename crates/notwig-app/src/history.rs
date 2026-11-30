use notwig_core::{ProjectDoc, ProjectSelection};

const MAX_UNDO: usize = 200;

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub doc: ProjectDoc,
    pub selection: ProjectSelection,
    pub structural: bool,
}

#[derive(Debug, Default)]
pub struct History {
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
}

impl History {
    pub fn record(&mut self, before: ProjectDoc, structural: bool) {
        self.record_with_selection(before, ProjectSelection::default(), structural);
    }

    pub fn record_with_selection(
        &mut self,
        before: ProjectDoc,
        selection: ProjectSelection,
        structural: bool,
    ) {
        self.undo.push(HistoryEntry {
            doc: before,
            selection,
            structural,
        });
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self, current: &ProjectDoc) -> Option<HistoryEntry> {
        self.undo_with_selection(current, ProjectSelection::default())
    }

    pub fn undo_with_selection(
        &mut self,
        current: &ProjectDoc,
        current_selection: ProjectSelection,
    ) -> Option<HistoryEntry> {
        let previous = self.undo.pop()?;
        self.redo.push(HistoryEntry {
            doc: current.clone(),
            selection: current_selection,
            structural: previous.structural,
        });
        Some(previous)
    }

    pub fn redo(&mut self, current: &ProjectDoc) -> Option<HistoryEntry> {
        self.redo_with_selection(current, ProjectSelection::default())
    }

    pub fn redo_with_selection(
        &mut self,
        current: &ProjectDoc,
        current_selection: ProjectSelection,
    ) -> Option<HistoryEntry> {
        let next = self.redo.pop()?;
        self.undo.push(HistoryEntry {
            doc: current.clone(),
            selection: current_selection,
            structural: next.structural,
        });
        Some(next)
    }

    #[doc(hidden)]
    #[must_use]
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}
