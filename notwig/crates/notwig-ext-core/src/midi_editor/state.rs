#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use notwig_core::edit::{Selection, TimeSelection};
use notwig_core::{ClipId, Norm01, NoteEntity, NoteId, RangeMus, TimeMus, TrackId};

use crate::state::{SelectionGroup, Viewport};
use notwig_ui::shell_widgets::beats_to_time;

use super::model::Pitch;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MidiEditorState {
    pub clip_id: ClipId,
    pub viewport: Viewport,
    pub pitch_scroll: f32,
    pub(crate) selected: SelectionGroup<NoteId>,
    pub(crate) time_selection: Option<RangeMus>,
    pub(crate) time_selection_explicit: bool,
    pub(crate) note_spans: BTreeMap<NoteId, RangeMus>,
    pub(crate) clipboard: NoteClipboard,
    pub(crate) drag: Option<NoteDrag>,
    pub(crate) velocity_drag: Option<VelocityDrag>,
    pub(crate) preview_range: Option<RangeMus>,
    pub(crate) marquee: Option<MarqueeDrag>,
    pub(crate) held_key: Option<(TrackId, NoteId, u8)>,
    pub(crate) preview_highlights: BTreeMap<u8, f64>,
    pub(crate) initialized: bool,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct NoteClipboard {
    pub(crate) notes: Vec<NoteEntity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum NoteDragMode {
    Move,
    ResizeStart,
    ResizeEnd,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct NoteOrigin {
    pub(crate) id: NoteId,
    pub(crate) start: TimeMus,
    pub(crate) length: TimeMus,
    pub(crate) pitch: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct NoteDrag {
    pub(crate) note_id: NoteId,
    pub(crate) mode: NoteDragMode,
    pub(crate) origin_pointer: egui::Pos2,
    pub(crate) origin_start: TimeMus,
    pub(crate) origin_length: TimeMus,
    pub(crate) origins: Vec<NoteOrigin>,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct VelocityDrag {
    pub(crate) note_id: NoteId,
    pub(crate) origin_velocity: f32,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct MarqueeDrag {
    pub(crate) origin_pointer: egui::Pos2,
    pub(crate) current_pointer: egui::Pos2,
}

pub(crate) fn all_pitches() -> BTreeSet<Pitch> {
    (0..=127).map(Pitch).collect()
}

/// Upper bound on the wall-clock length of a UI-triggered note audition. A
/// click on a long note should give a short reference, not sustain it for its
/// whole duration.
pub(crate) const MAX_PREVIEW_SECONDS: f64 = 0.25;

pub(crate) fn capped_preview_length(length: TimeMus, tempo_bpm: f64) -> TimeMus {
    let max_beats = MAX_PREVIEW_SECONDS * tempo_bpm.max(1.0) / 60.0;
    length.min(beats_to_time(max_beats))
}

pub(crate) fn preview_highlight_seconds(length: TimeMus, tempo_bpm: f64) -> f64 {
    (length.as_f64() * 60.0 / tempo_bpm.max(1.0)).clamp(0.08, MAX_PREVIEW_SECONDS)
}

impl MidiEditorState {
    pub fn new(clip_id: ClipId) -> Self {
        Self {
            clip_id,
            viewport: Viewport {
                start: TimeMus::zero(),
                pixels_per_beat: 80.0,
            },
            pitch_scroll: 36.0,
            selected: SelectionGroup::default(),
            time_selection: None,
            time_selection_explicit: false,
            note_spans: BTreeMap::new(),
            clipboard: NoteClipboard::default(),
            drag: None,
            velocity_drag: None,
            preview_range: None,
            marquee: None,
            held_key: None,
            preview_highlights: BTreeMap::new(),
            initialized: false,
        }
    }

    /// Refresh the note extents used to derive a time range from object
    /// selection. The editor calls this before handling interactions and after
    /// every note edit.
    #[doc(hidden)]
    pub fn sync_notes(&mut self, notes: &[NoteEntity]) {
        self.note_spans = notes
            .iter()
            .map(|note| {
                let span = RangeMus::new(note.start, note.start + note.length)
                    .unwrap_or_else(|_| RangeMus::new(note.start, note.start).unwrap());
                (note.id, span)
            })
            .collect();
    }

    fn recompute_derived_time(&mut self) {
        if self.time_selection_explicit && self.time_selection.is_some() {
            return;
        }
        let mut start: Option<TimeMus> = None;
        let mut end: Option<TimeMus> = None;
        for id in self.selected.iter() {
            let Some(span) = self.note_spans.get(id) else {
                continue;
            };
            start = Some(start.map_or(span.start, |value| value.min(span.start)));
            end = Some(end.map_or(span.end, |value| value.max(span.end)));
        }
        self.time_selection = match (start, end) {
            (Some(start), Some(end)) => RangeMus::new(start, end).ok(),
            _ => None,
        };
    }

    #[doc(hidden)]
    pub fn select_note(&mut self, id: NoteId, additive: bool) {
        if additive {
            self.selected.toggle(id);
        } else {
            self.selected.clear();
            self.selected.select_only(id);
            self.time_selection = None;
            self.time_selection_explicit = false;
        }
        self.recompute_derived_time();
    }

    #[doc(hidden)]
    pub fn select_notes(&mut self, ids: impl IntoIterator<Item = NoteId>) {
        self.selected.clear();
        for id in ids {
            self.selected.insert(id);
        }
        self.recompute_derived_time();
    }

    #[doc(hidden)]
    pub fn select_all_notes(&mut self, notes: &[NoteEntity]) {
        self.selected.clear();
        self.time_selection = None;
        self.time_selection_explicit = false;
        for note in notes {
            self.selected.insert(note.id);
        }
        self.sync_notes(notes);
        self.recompute_derived_time();
    }

    #[doc(hidden)]
    pub fn select_time(&mut self, range: RangeMus) {
        self.selected.clear();
        self.time_selection = Some(range);
        self.time_selection_explicit = true;
    }

    #[doc(hidden)]
    pub fn shift_time_selection(&mut self, delta: TimeMus) {
        if let Some(range) = self.time_selection
            && let Ok(shifted) = RangeMus::new(range.start + delta, range.end + delta)
        {
            self.time_selection = Some(shifted);
        }
    }

    pub fn select_marquee(&mut self, ids: impl IntoIterator<Item = NoteId>, range: RangeMus) {
        self.selected.clear();
        for id in ids {
            self.selected.insert(id);
        }
        self.time_selection = Some(range);
        self.time_selection_explicit = true;
    }

    #[doc(hidden)]
    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.time_selection = None;
        self.time_selection_explicit = false;
    }

    #[doc(hidden)]
    pub fn selected_is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    #[doc(hidden)]
    pub fn selected_contains(&self, id: NoteId) -> bool {
        self.selected.contains(&id)
    }

    #[doc(hidden)]
    pub fn selected_ids(&self) -> Vec<NoteId> {
        self.selected.iter().copied().collect()
    }

    #[doc(hidden)]
    #[doc(hidden)]
    pub fn selected_note_ids(&self) -> Vec<NoteId> {
        self.selected.iter().copied().collect()
    }

    pub fn time_selection(&self) -> Option<RangeMus> {
        self.time_selection
    }

    #[doc(hidden)]
    pub(crate) fn selection_snapshot(&self) -> (SelectionGroup<NoteId>, Option<RangeMus>) {
        (self.selected.clone(), self.time_selection)
    }

    pub(crate) fn apply_selection_snapshot(
        &mut self,
        selected: SelectionGroup<NoteId>,
        time: Option<RangeMus>,
    ) {
        self.selected = selected;
        self.time_selection = time;
        self.time_selection_explicit = time.is_some();
    }

    pub fn selection_mode(&self) -> Option<notwig_core::edit::SelectionMode> {
        self.selection().mode()
    }

    #[doc(hidden)]
    pub fn selection(&self) -> Selection<Pitch, NoteId> {
        Selection {
            objects: self.selected.iter().copied().collect(),
            time: self.time_selection.map(|span| TimeSelection {
                span,
                lanes: all_pitches(),
            }),
        }
    }

    #[doc(hidden)]
    pub(crate) fn default_velocity() -> Norm01 {
        Norm01::clamped(0.8)
    }

    pub(crate) fn select_one(&mut self, id: NoteId) {
        self.select_note(id, false);
    }
}
