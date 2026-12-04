mod assets;
mod audio;
mod automation;
mod clips;
mod devices;
mod dispatch;
mod notes;
mod tracks;
mod transport;

use crate::domain::ProjectDoc;
use crate::protocol::{AffectedSet, DocChange, EngineEffect, EngineMsg, StateDelta};

pub(crate) use audio::audio_slice_window_set;
pub use dispatch::apply;
pub use tracks::create_track;

#[derive(Debug, Clone, PartialEq)]
pub struct ApplyResult {
    pub doc: ProjectDoc,
    pub delta: StateDelta,
    pub engine_msgs: Vec<EngineMsg>,
}

/// One command applied to a mutable draft without validation or revision.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyOutcome {
    pub changes: Vec<DocChange>,
    pub affected: AffectedSet,
    pub engine_msgs: Vec<EngineMsg>,
    pub engine: EngineEffect,
}

/// Applies one command in place.
///
/// This is the draft-building primitive for `DocumentEdit`. It does not clone
/// the document, validate the whole document, or allocate a revision.
pub fn apply_in_place(
    doc: &mut ProjectDoc,
    command: &crate::protocol::Command,
) -> Result<ApplyOutcome, crate::CoreError> {
    dispatch::apply_in_place(doc, command)
}

/// Validates a draft and allocates its one transaction revision.
pub fn finalize(doc: &mut ProjectDoc) -> Result<u64, crate::CoreError> {
    doc.validate()?;
    let rev = doc.allocate_revision();
    doc.meta.modified_utc = doc.meta.modified_utc.max(doc.meta.created_utc);
    Ok(rev)
}
