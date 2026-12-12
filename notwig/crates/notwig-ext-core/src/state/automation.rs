#![allow(dead_code)]

use std::collections::BTreeSet;

use notwig_core::{AutomationLaneId, Curve, CurvePoint, RangeMus};

use crate::state::Viewport;
use notwig_ui::shell_widgets::line_editor::LineEditorState;

/// In-progress point drag with frozen value/time mapping.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct AutomationDrag {
    pub(crate) last: egui::Pos2,
    pub(crate) min_time: f64,
    pub(crate) time_span: f64,
    pub(crate) min_value: f64,
    pub(crate) value_span: f64,
}

/// Persistent editor state for one whole-lane automation curve.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AutomationEditorState {
    pub lane_id: AutomationLaneId,
    pub viewport: Viewport,
    pub curve: Curve,
    pub selected: BTreeSet<usize>,
    pub time_selection: Option<RangeMus>,
    pub line_state: LineEditorState,
    pub initialized: bool,
    pub(crate) drag: Option<AutomationDrag>,
    pub(crate) last_click: Option<(f64, egui::Pos2)>,
}

impl AutomationEditorState {
    fn replace_points(&mut self, points: Vec<CurvePoint>) -> bool {
        match Curve::from_points(points) {
            Ok(curve) => {
                self.curve = curve;
                true
            }
            Err(_) => false,
        }
    }

    /// Adds a linear point and clears the selection.
    pub(crate) fn add_point(&mut self, time: f64, value: f64) -> bool {
        let mut points = self.curve.points().to_vec();
        points.push(CurvePoint::new(
            crate::shell::beats_to_time(time.max(0.0)),
            value,
        ));
        if self.replace_points(points) {
            self.selected.clear();
            self.time_selection = None;
            true
        } else {
            false
        }
    }

    /// Removes every selected point.
    pub(crate) fn delete_selected(&mut self) -> bool {
        if self.selected.is_empty() {
            return false;
        }
        let selected = self.selected.clone();
        let points = self
            .curve
            .points()
            .iter()
            .enumerate()
            .filter(|(index, _)| !selected.contains(index))
            .map(|(_, point)| *point)
            .collect::<Vec<_>>();
        if self.replace_points(points) {
            self.selected.clear();
            true
        } else {
            false
        }
    }

    /// Moves selected points by a time/value delta, without crossing unselected
    /// neighbours.
    pub(crate) fn move_selected(&mut self, delta_time: f64, delta_value: f64) -> bool {
        if self.selected.is_empty() {
            return false;
        }
        let selected = self.selected.clone();
        let mut points = self.curve.points().to_vec();
        for index in &selected {
            let Some(point) = points.get(*index).copied() else {
                continue;
            };
            let lower = points[..*index]
                .iter()
                .enumerate()
                .rev()
                .find(|(neighbour, _)| !selected.contains(neighbour))
                .map(|(_, point)| point.time.as_f64());
            let upper = points[*index + 1..]
                .iter()
                .enumerate()
                .find(|(offset, _)| !selected.contains(&(*index + 1 + offset)))
                .map(|(_, point)| point.time.as_f64());
            let mut time = (point.time.as_f64() + delta_time).max(0.0);
            if let Some(lower) = lower {
                time = time.max(lower);
            }
            if let Some(upper) = upper {
                time = time.min(upper);
            }
            points[*index].time = crate::shell::beats_to_time(time);
            points[*index].value += delta_value;
        }
        self.replace_points(points)
    }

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
            drag: None,
            last_click: None,
        }
    }
}
