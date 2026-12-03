#![allow(dead_code)]

use std::collections::BTreeSet;

use notwig_core::{AutomationLaneId, Curve, RangeMus};

use crate::state::Viewport;
use crate::widgets::line_editor::LineEditorState;

/// Persistent editor state for one whole-lane automation curve.
#[derive(Debug, Clone)]
pub struct AutomationEditorState {
    pub lane_id: AutomationLaneId,
    pub viewport: Viewport,
    pub curve: Curve,
    pub selected: BTreeSet<usize>,
    pub time_selection: Option<RangeMus>,
    pub line_state: LineEditorState,
    pub initialized: bool,
}

impl AutomationEditorState {
    pub(crate) fn selection_snapshot(&self) -> (BTreeSet<usize>, Option<RangeMus>) {
        (self.selected.clone(), self.time_selection)
    }

    pub(crate) fn apply_selection_snapshot(
        &mut self,
        selected: BTreeSet<usize>,
        time: Option<RangeMus>,
    ) {
        self.selected = selected;
        self.time_selection = time;
    }

    #[must_use]
    pub fn new(lane_id: AutomationLaneId, curve: Curve) -> Self {
        Self {
            lane_id,
            viewport: Viewport::default(),
            curve,
            selected: BTreeSet::new(),
            time_selection: None,
            line_state: LineEditorState::default(),
            initialized: false,
        }
    }
}
