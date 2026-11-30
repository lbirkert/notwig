use notwig_core::protocol::Command;
use notwig_core::{
    ApplyOutcome, CommandPayload, CoreError, EngineEffect, ProjectDoc, ProjectSelection,
};

use super::Workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoPolicy {
    Record,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    Stale,
    Poisoned,
    Core(CoreError),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stale => formatter.write_str("edit is stale"),
            Self::Poisoned => formatter.write_str("edit was abandoned after an error"),
            Self::Core(error) => error.fmt(formatter),
        }
    }
}

impl From<CoreError> for EditError {
    fn from(error: CoreError) -> Self {
        Self::Core(error)
    }
}

pub struct DocumentEdit {
    pub(super) base_epoch: u64,
    pub(super) draft: ProjectDoc,
    pub(super) selection: ProjectSelection,
    pub(super) base_selection: ProjectSelection,
    pub(super) engine: EngineEffect,
    pub(super) undo: UndoPolicy,
    pub(super) preserve_playhead: bool,
    pub(super) poisoned: bool,
}

impl DocumentEdit {
    pub fn apply(&mut self, payload: CommandPayload) -> Result<ApplyOutcome, EditError> {
        if self.poisoned {
            return Err(EditError::Poisoned);
        }
        if matches!(
            &payload,
            CommandPayload::SetTransport {
                playing: None,
                playhead: None,
                ..
            }
        ) {
            self.preserve_playhead = true;
        }
        match notwig_core::apply_in_place(&mut self.draft, &Command::new(payload)) {
            Ok(outcome) => {
                self.engine = self.engine.combine(outcome.engine);
                Ok(outcome)
            }
            Err(error) => {
                self.poisoned = true;
                Err(EditError::Core(error))
            }
        }
    }

    #[must_use]
    pub fn doc(&self) -> &ProjectDoc {
        &self.draft
    }

    pub fn set_selection(&mut self, selection: ProjectSelection) {
        self.selection = selection;
    }

    #[must_use]
    pub fn selection(&self) -> &ProjectSelection {
        &self.selection
    }

    #[must_use]
    pub fn is_poisoned(&self) -> bool {
        self.poisoned
    }
}

impl Workspace {
    pub fn begin_edit(&self, undo: UndoPolicy) -> DocumentEdit {
        DocumentEdit {
            base_epoch: self.edit_epoch,
            draft: self.doc.clone(),
            selection: self.selection.clone(),
            base_selection: self.selection.clone(),
            engine: EngineEffect::None,
            undo,
            preserve_playhead: false,
            poisoned: false,
        }
    }

    pub fn commit_edit(&mut self, edit: DocumentEdit) -> Result<(), EditError> {
        if edit.poisoned {
            return Err(EditError::Poisoned);
        }
        if edit.base_epoch != self.edit_epoch {
            return Err(EditError::Stale);
        }
        if edit.draft == self.doc {
            if edit.selection != self.selection {
                self.selection = edit.selection;
                self.selection.prune(&self.doc);
            }
            return Ok(());
        }

        let before = self.doc.clone();
        let before_selection = edit.base_selection;
        let mut doc = edit.draft;
        notwig_core::finalize(&mut doc)?;
        self.doc = doc;
        self.selection = edit.selection;
        self.selection.prune(&self.doc);
        self.dirty = true;
        self.bump_edit_epoch();
        tracing::debug!(
            revision = self.doc.revision,
            structural = matches!(edit.engine, EngineEffect::Structural),
            undo = edit.undo == UndoPolicy::Record,
            "committed document edit"
        );
        if edit.undo == UndoPolicy::Record {
            self.history.record_with_selection(
                before,
                before_selection,
                matches!(edit.engine, EngineEffect::Structural),
            );
        }
        match edit.engine {
            EngineEffect::Structural => self.request_engine_rebuild(),
            EngineEffect::Metronome => self.publish_metronome(),
            EngineEffect::Transport { all_notes_off } => {
                let playhead = if edit.preserve_playhead {
                    self.preserved_playhead_samples()
                } else {
                    self.doc
                        .tempo_map()
                        .mus_to_samples(self.doc.transport.playhead)
                };
                let transport = self.transport_update(playhead);
                self.publish_engine_control(Some(transport), all_notes_off, None);
            }
            EngineEffect::Sync => self.publish_engine_control(None, false, None),
            EngineEffect::None => {}
        }
        self.error = None;
        Ok(())
    }
}
