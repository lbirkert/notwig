//! Shared drop target types.

use crate::{ClipId, TrackId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropAudioTarget {
    Track(TrackId),
    NewTrack { index: usize },
    ClipEditor { clip_id: ClipId },
}
