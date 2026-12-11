#![allow(dead_code)]

use std::collections::BTreeSet;

use notwig_core::edit::Selection;
use notwig_core::{ClipId, RangeMus, SliceId, TimeMus};

use crate::state::{SelectionGroup, Viewport};
use notwig_ui::shell_widgets::line_editor::LineEditorState;

use super::model::ClipLane;

/// Active audio editor surface.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AudioSubEditor {
    /// Editable audio events on the clip timeline.
    #[default]
    AudioEvents,
    /// Per-event gain, or clip gain when the clip is not in slice mode.
    Gain,
    /// A sub-editor contributed by an extension.
    Extension(String),
}

impl AudioSubEditor {
    /// Built-in sub-editors in selector order.
    pub const ALL: [Self; 2] = [Self::AudioEvents, Self::Gain];

    /// Human-readable label for built-in sub-editors.
    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::AudioEvents => "Audio Events",
            Self::Gain => "Gain",
            Self::Extension(id) => id,
        }
    }

    /// Returns the extension contribution id when this is an extension entry.
    #[must_use]
    pub fn extension_id(&self) -> Option<&str> {
        match self {
            Self::Extension(id) => Some(id),
            Self::AudioEvents | Self::Gain => None,
        }
    }

    /// Returns whether this surface edits a shared time/value curve.
    #[must_use]
    pub fn is_curve(&self) -> bool {
        matches!(self, Self::Gain | Self::Extension(_))
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClipEditorState {
    pub clip_id: ClipId,
    pub viewport: Viewport,
    /// Active audio editor surface. Ephemeral UI state.
    pub sub_editor: AudioSubEditor,
    pub(crate) selected: SelectionGroup<SliceId>,
    pub(crate) bar_selection: Option<RangeMus>,
    pub(crate) drag: Option<SliceDrag>,
    pub(crate) slice_clipboard: Vec<notwig_core::sequencer::AudioSlice>,
    pub(crate) edge_drag: Option<ClipEdgeDrag>,
    pub(crate) preview_range: Option<RangeMus>,
    pub(crate) range_start: Option<TimeMus>,
    pub(crate) bar_drag: Option<BarDrag>,
    pub(crate) curve_selection: BTreeSet<usize>,
    pub(crate) curve_drag: Option<CurveDrag>,
    pub(crate) curve_last_click: Option<(f64, egui::Pos2)>,
    pub(crate) line_editor: LineEditorState,
    pub(crate) initialized: bool,
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SliceDragMode {
    Move,
    TrimStart,
    TrimEnd,
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SliceDrag {
    pub(crate) slice_id: SliceId,
    pub(crate) mode: SliceDragMode,
    pub(crate) origin_pointer: egui::Pos2,
    pub(crate) origin_start: TimeMus,
    pub(crate) origin_source_start: u64,
    pub(crate) origin_source_end: u64,
    pub(crate) origin_silent_prefix: u64,
}

/// In-progress gain-curve point drag with frozen mapping.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct CurveDrag {
    pub(crate) last: egui::Pos2,
    pub(crate) time_span: f64,
    pub(crate) value_span: f64,
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClipEdge {
    Start,
    End,
}

#[doc(hidden)]
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct ClipEdgeDrag {
    pub(crate) edge: ClipEdge,
    pub(crate) start_pointer: egui::Pos2,
    pub(crate) origin: RangeMus,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct BarDrag {
    pub(crate) start_pointer: egui::Pos2,
    pub(crate) origin: RangeMus,
    pub(crate) slices: Vec<SliceId>,
}

impl ClipEditorState {
    pub fn new(clip_id: ClipId) -> Self {
        Self {
            clip_id,
            viewport: Viewport {
                start: TimeMus::zero(),
                pixels_per_beat: 80.0,
            },
            sub_editor: AudioSubEditor::AudioEvents,
            selected: SelectionGroup::default(),
            bar_selection: None,
            drag: None,
            slice_clipboard: Vec::new(),
            edge_drag: None,
            preview_range: None,
            range_start: None,
            bar_drag: None,
            curve_selection: BTreeSet::new(),
            curve_drag: None,
            curve_last_click: None,
            line_editor: LineEditorState::default(),
            initialized: false,
        }
    }

    /// Switches the active surface and clears transient curve state.
    pub(crate) fn switch_sub_editor(&mut self, sub_editor: AudioSubEditor) {
        self.sub_editor = sub_editor;
        self.drag = None;
        self.curve_selection.clear();
        self.curve_drag = None;
        self.curve_last_click = None;
        self.line_editor.cancel_gestures();
    }

    #[doc(hidden)]
    pub fn select_node(&mut self, id: SliceId, additive: bool) {
        if additive {
            self.selected.toggle(id);
        } else {
            self.selected.clear();
            self.bar_selection = None;
            self.selected.select_only(id);
        }
    }

    #[doc(hidden)]
    pub fn select_curve_point(&mut self, index: usize, additive: bool) {
        if additive {
            if !self.curve_selection.remove(&index) {
                self.curve_selection.insert(index);
            }
        } else {
            self.curve_selection.clear();
            self.curve_selection.insert(index);
        }
    }

    #[doc(hidden)]
    pub fn select_bar(&mut self, range: RangeMus) {
        self.selected.clear();
        self.bar_selection = Some(range);
    }

    #[doc(hidden)]
    pub fn select_all(&mut self, slices: impl IntoIterator<Item = SliceId>) {
        self.selected.clear();
        self.bar_selection = None;
        for id in slices {
            self.selected.insert(id);
        }
    }

    #[doc(hidden)]
    pub(crate) fn selection_snapshot(
        &self,
    ) -> (SelectionGroup<SliceId>, Option<RangeMus>, BTreeSet<usize>) {
        (
            self.selected.clone(),
            self.bar_selection,
            self.curve_selection.clone(),
        )
    }

    pub(crate) fn apply_selection_snapshot(
        &mut self,
        selected: SelectionGroup<SliceId>,
        time: Option<RangeMus>,
        curve: BTreeSet<usize>,
    ) {
        self.selected = selected;
        self.bar_selection = time;
        self.curve_selection = curve;
    }

    pub fn selection_mode(&self) -> Option<notwig_core::edit::SelectionMode> {
        let selection = if self.selected.is_empty() {
            self.bar_selection.map_or_else(Selection::default, |range| {
                Selection::time(range, [ClipLane])
            })
        } else {
            Selection::objects(self.selected.iter().copied())
        };
        selection.mode()
    }

    #[doc(hidden)]
    pub fn selected_slice_ids(&self) -> Vec<SliceId> {
        self.selected.iter().copied().collect()
    }

    #[doc(hidden)]
    pub fn selected_is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    #[doc(hidden)]
    pub fn selected_contains(&self, id: SliceId) -> bool {
        self.selected.contains(&id)
    }

    #[doc(hidden)]
    pub fn bar_selection(&self) -> Option<RangeMus> {
        self.bar_selection
    }
}
