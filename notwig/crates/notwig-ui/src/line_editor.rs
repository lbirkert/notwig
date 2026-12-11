//! Reusable time/value line editor for automation and clip modulation.

use std::collections::BTreeSet;

use egui::{Color32, Id, Pos2, Rect, Sense, Stroke, Vec2};
use notwig_core::{Curve, CurvePoint, MAX_CURVATURE, MIN_CURVATURE, RangeMus, TimeMus};

use crate::fine_drag::FineDrag;
use crate::palette;
use crate::timeline_grid::TimelineGrid;
use notwig_core::beats_to_time;

const POINT_RADIUS: f32 = 4.5;
const POINT_HIT_RADIUS: f32 = 9.0;
const LINE_HIT_RADIUS: f32 = 7.0;
const TIME_EPSILON: f64 = 1e-6;
const CURVE_SAMPLES: usize = 20;
const FINE_RATIO: f64 = 8.0;

/// Layout and value mapping for a line editor.
#[derive(Debug, Clone, Copy)]
pub struct LineEditorConfig {
    /// Lowest point value.
    pub value_min: f64,
    /// Highest point value.
    pub value_max: f64,
    /// Optional reference value drawn as a horizontal guide.
    pub baseline: Option<f64>,
    /// Optional value used as the fill baseline. `None` fills to the bottom.
    pub fill_baseline: Option<f64>,
    /// Optional lower time bound for point edits.
    pub min_time: Option<TimeMus>,
    /// Optional upper time bound for point edits.
    pub max_time: Option<TimeMus>,
    /// Formats a value for hover text.
    pub format_value: Option<fn(f64) -> String>,
}

impl Default for LineEditorConfig {
    fn default() -> Self {
        Self {
            value_min: 0.0,
            value_max: 1.0,
            baseline: None,
            fill_baseline: None,
            min_time: None,
            max_time: None,
            format_value: None,
        }
    }
}

/// Persistent selection and gesture state for a line editor.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LineEditorState {
    drag: Option<PointDrag>,
    segment: Option<SegmentDrag>,
    marquee: Option<MarqueeDrag>,
}

#[doc(hidden)]
pub mod test_api {
    pub use super::{
        LineEditorConfig, LineEditorResponse, LineEditorState, show, show_with_background,
    };
}

impl LineEditorState {
    /// Cancels in-progress point, segment, and marquee gestures.
    pub fn cancel_gestures(&mut self) {
        self.drag = None;
        self.segment = None;
        self.marquee = None;
    }
}

/// Result of one line-editor frame.
#[derive(Debug, Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub struct LineEditorResponse {
    /// The curve changed this frame.
    pub changed: bool,
    /// A gesture ended and the caller should commit one edit.
    pub committed: bool,
    /// The selection changed this frame.
    pub selection_changed: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct PointDrag {
    origin_pointer: Pos2,
    origin_curve: Curve,
    origin_time_selection: Option<RangeMus>,
    selected: BTreeSet<usize>,
    primary: usize,
    time_drag: FineDrag,
    value_drag: FineDrag,
    last_time_delta: f64,
    changed: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SegmentDrag {
    origin_pointer: Pos2,
    origin_curve: Curve,
    left: usize,
    mode: SegmentMode,
    value_drag: FineDrag,
    changed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum SegmentMode {
    Curvature,
    Move,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct MarqueeDrag {
    origin: Pos2,
    current: Pos2,
}

/// Shows a reusable line editor over `curve`.
pub fn show(
    ui: &mut egui::Ui,
    rect: Rect,
    id: Id,
    timeline: TimelineGrid,
    config: &LineEditorConfig,
    curve: &mut Curve,
    selected: &mut BTreeSet<usize>,
    time_selection: &mut Option<RangeMus>,
    state: &mut LineEditorState,
) -> LineEditorResponse {
    show_with_background(
        ui,
        rect,
        id,
        timeline,
        config,
        curve,
        selected,
        time_selection,
        state,
        &mut |_, _| {},
    )
}

/// Shows a line editor and lets the caller paint a background from the current
/// preview curve after interaction and before the curve is drawn.
#[allow(clippy::too_many_arguments)]
pub fn show_with_background(
    ui: &mut egui::Ui,
    rect: Rect,
    id: Id,
    timeline: TimelineGrid,
    config: &LineEditorConfig,
    curve: &mut Curve,
    selected: &mut BTreeSet<usize>,
    time_selection: &mut Option<RangeMus>,
    state: &mut LineEditorState,
    paint_background: &mut dyn FnMut(&mut egui::Ui, &Curve),
) -> LineEditorResponse {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return LineEditorResponse::default();
    }
    if state.drag.is_none() && state.segment.is_none() && state.marquee.is_none() {
        selected.retain(|index| *index < curve.len());
    }
    let modifiers = ui.input(|input| input.modifiers);
    let bypass = modifiers.shift;
    let mut response = LineEditorResponse::default();

    let background = ui.interact(rect, id.with("line-editor-bg"), Sense::click_and_drag());
    let (primary_pressed, primary_released, press_origin) = ui.input(|input| {
        (
            input.pointer.primary_pressed(),
            input.pointer.primary_released(),
            input.pointer.press_origin(),
        )
    });
    let gesture_origin = press_origin
        .or_else(|| background.interact_pointer_pos())
        .or_else(|| ui.input(|input| input.pointer.hover_pos()));
    let point_at_origin =
        gesture_origin.and_then(|pointer| point_index_at(curve, timeline, rect, config, pointer));
    let pointer_over_point = point_at_origin.is_some();

    if let Some(segment) = &state.segment {
        ui.ctx().set_cursor_icon(match segment.mode {
            SegmentMode::Curvature => egui::CursorIcon::ResizeNwSe,
            SegmentMode::Move => egui::CursorIcon::ResizeVertical,
        });
    } else if let Some(pointer) = ui.input(|input| input.pointer.hover_pos())
        && !pointer_over_point
        && line_hit(curve, timeline, rect, config, pointer)
    {
        if modifiers.alt {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        } else if modifiers.command {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        } else {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
    }

    // Clicking the line inserts a point immediately and starts a point drag.
    if primary_pressed
        && !pointer_over_point
        && !modifiers.alt
        && !modifiers.command
        && let Some(pointer) = gesture_origin
        && line_hit(curve, timeline, rect, config, pointer)
    {
        let time = clamp_time(
            timeline.snap(time_for_x(timeline, rect, pointer.x), bypass),
            config,
        );
        let value = curve.value_at(time, value_for_y(config, rect, pointer.y));
        if let Some(point) = add_point(curve, time, value) {
            if modifiers.shift {
                selected.insert(point);
            } else {
                selected.clear();
                selected.insert(point);
                *time_selection = RangeMus::new(time, time).ok();
            }
            state.drag = Some(PointDrag {
                origin_pointer: pointer,
                origin_curve: curve.clone(),
                origin_time_selection: *time_selection,
                selected: selected.clone(),
                primary: point,
                time_drag: FineDrag::default(),
                value_drag: FineDrag::default(),
                last_time_delta: 0.0,
                changed: true,
            });
            response.changed = true;
            response.selection_changed = true;
        }
    }

    if background.clicked()
        && !pointer_over_point
        && state.drag.is_none()
        && !modifiers.alt
        && !modifiers.command
        && let Some(pointer) = background
            .interact_pointer_pos()
            .or_else(|| ui.input(|input| input.pointer.hover_pos()))
    {
        let time = clamp_time(
            timeline.snap(time_for_x(timeline, rect, pointer.x), bypass),
            config,
        );
        selected.clear();
        *time_selection = RangeMus::new(time, time).ok();
        response.selection_changed = true;
    }

    if background.drag_started()
        && let Some(pointer) = drag_start_pos(ui, &background)
    {
        if state.drag.is_some() {
            // A line click already started the new point drag.
        } else if let Some(index) = point_at_origin {
            let additive = modifiers.command || modifiers.shift;
            if !selected.contains(&index) {
                if additive {
                    selected.insert(index);
                } else {
                    selected.clear();
                    selected.insert(index);
                }
                response.selection_changed = true;
            }
            state.drag = Some(PointDrag {
                origin_pointer: pointer,
                origin_curve: curve.clone(),
                origin_time_selection: *time_selection,
                selected: selected.clone(),
                primary: index,
                time_drag: FineDrag::default(),
                value_drag: FineDrag::default(),
                last_time_delta: 0.0,
                changed: false,
            });
        } else if (modifiers.alt || modifiers.command)
            && let Some(left) = segment_left_at(curve, timeline, rect, pointer.x)
        {
            state.segment = Some(SegmentDrag {
                origin_pointer: pointer,
                origin_curve: curve.clone(),
                left,
                mode: if modifiers.alt {
                    SegmentMode::Curvature
                } else {
                    SegmentMode::Move
                },
                value_drag: FineDrag::default(),
                changed: false,
            });
        } else {
            state.marquee = Some(MarqueeDrag {
                origin: pointer,
                current: pointer,
            });
            *time_selection = marquee_time_selection(
                curve,
                timeline,
                rect,
                &MarqueeDrag {
                    origin: pointer,
                    current: pointer,
                },
                selected,
                bypass,
            );
        }
    }

    if background.dragged()
        && let Some(pointer) = background.interact_pointer_pos()
    {
        if let Some(drag) = state.drag.as_mut() {
            response.changed |= apply_point_drag(
                drag,
                pointer,
                timeline,
                rect,
                config,
                modifiers.shift,
                curve,
                selected,
                time_selection,
            );
        }
        if let Some(marquee) = &mut state.marquee {
            marquee.current = pointer;
            let selection = marquee_selection(curve, timeline, rect, config, marquee);
            let selection_changed = selection != *selected;
            if selection_changed {
                *selected = selection;
                response.selection_changed = true;
            }
            *time_selection =
                marquee_time_selection(curve, timeline, rect, marquee, selected, bypass);
            let _ = selection_changed;
        }
        if let Some(segment) = &mut state.segment {
            response.changed |=
                apply_segment_drag(segment, pointer, rect, config, modifiers.shift, curve);
        }
    }

    let release_pointer = background
        .interact_pointer_pos()
        .or_else(|| ui.input(|input| input.pointer.latest_pos()));

    if background.drag_stopped() {
        if let (Some(drag), Some(pointer)) = (state.drag.as_mut(), release_pointer) {
            response.changed |= apply_point_drag(
                drag,
                pointer,
                timeline,
                rect,
                config,
                modifiers.shift,
                curve,
                selected,
                time_selection,
            );
        }
        if let Some(drag) = state.drag.take() {
            response.changed |= drag.changed;
            response.committed |= drag.changed;
        }
        if let (Some(segment), Some(pointer)) = (state.segment.as_mut(), release_pointer) {
            response.changed |=
                apply_segment_drag(segment, pointer, rect, config, modifiers.shift, curve);
        }
        if let Some(segment) = state.segment.take() {
            response.changed |= segment.changed;
            response.committed |= segment.changed;
        }
        if let Some(mut marquee) = state.marquee.take() {
            if let Some(pointer) = release_pointer {
                marquee.current = pointer;
            }
            let selection = marquee_selection(curve, timeline, rect, config, &marquee);
            if selection != *selected {
                *selected = selection;
                response.selection_changed = true;
            }
            *time_selection =
                marquee_time_selection(curve, timeline, rect, &marquee, selected, bypass);
        }
    }

    // A click on the line starts a point drag on press. Commit the final
    // pointer position even when egui never crossed its drag threshold.
    if primary_released {
        if let (Some(drag), Some(pointer)) = (state.drag.as_mut(), release_pointer) {
            response.changed |= apply_point_drag(
                drag,
                pointer,
                timeline,
                rect,
                config,
                modifiers.shift,
                curve,
                selected,
                time_selection,
            );
        }
        if let Some(drag) = state.drag.take() {
            response.changed |= drag.changed;
            response.committed |= drag.changed;
        }
        if let (Some(segment), Some(pointer)) = (state.segment.as_mut(), release_pointer) {
            response.changed |=
                apply_segment_drag(segment, pointer, rect, config, modifiers.shift, curve);
        }
        if let Some(segment) = state.segment.take() {
            response.changed |= segment.changed;
            response.committed |= segment.changed;
        }
    }

    // Keep the preview alive between press and egui's drag threshold so a
    // freshly inserted point does not flicker out for a frame.
    if ui.input(|input| input.pointer.primary_down())
        && !background.dragged()
        && let Some(drag) = state.drag.as_mut()
    {
        let pointer = ui
            .input(|input| {
                input
                    .pointer
                    .interact_pos()
                    .or_else(|| input.pointer.hover_pos())
            })
            .or(release_pointer)
            .unwrap_or(drag.origin_pointer);
        response.changed |= apply_point_drag(
            drag,
            pointer,
            timeline,
            rect,
            config,
            modifiers.shift,
            curve,
            selected,
            time_selection,
        );
    }

    let points = curve.points().to_vec();
    for (index, point) in points.iter().enumerate() {
        let center = egui::pos2(
            x_for_time(timeline, rect, point.time),
            y_for_value(config, rect, point.value),
        );
        let hit = Rect::from_center_size(center, Vec2::splat(POINT_HIT_RADIUS * 2.0));
        let point_id = id.with(("point", index));
        let point_response = ui.interact(hit, point_id, Sense::click());
        if point_response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if point_response.double_clicked() && selected.contains(&index) {
            let points: Vec<CurvePoint> = curve
                .points()
                .iter()
                .enumerate()
                .filter(|(candidate, _)| *candidate != index)
                .map(|(_, point)| *point)
                .collect();
            if let Ok(next) = Curve::from_points(points) {
                *curve = next;
                selected.clear();
                response.changed = true;
                response.committed = true;
                response.selection_changed = true;
            }
            continue;
        }
        if point_response.clicked() {
            let additive = modifiers.command || modifiers.shift;
            if additive {
                if !selected.remove(&index) {
                    selected.insert(index);
                }
            } else if !selected.contains(&index) {
                selected.clear();
                selected.insert(index);
                *time_selection = RangeMus::new(point.time, point.time).ok();
            }
            response.selection_changed = true;
        }
        if let Some(format) = config.format_value {
            let _ = point_response.on_hover_text(format(point.value));
        }
    }

    paint_background(ui, curve);
    draw_curve(
        ui,
        rect,
        timeline,
        config,
        curve,
        selected,
        time_selection.as_ref(),
        state,
    );
    response
}

fn draw_curve(
    ui: &mut egui::Ui,
    rect: Rect,
    timeline: TimelineGrid,
    config: &LineEditorConfig,
    curve: &Curve,
    selected: &BTreeSet<usize>,
    time_selection: Option<&RangeMus>,
    state: &LineEditorState,
) {
    let painter = ui.painter().with_clip_rect(rect);
    if let Some(range) = time_selection {
        let x1 = x_for_time(timeline, rect, range.start);
        let x2 = x_for_time(timeline, rect, range.end);
        let selection = Rect::from_min_max(
            egui::pos2(x1, rect.top()),
            egui::pos2(x2.max(x1), rect.bottom()),
        );
        painter.rect_filled(
            selection,
            egui::CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(255, 210, 120, 18),
        );
        painter.line_segment(
            [selection.left_top(), selection.left_bottom()],
            Stroke::new(1.0_f32, palette::ACCENT),
        );
        painter.line_segment(
            [selection.right_top(), selection.right_bottom()],
            Stroke::new(1.0_f32, palette::ACCENT),
        );
    }
    if let Some(baseline) = config.baseline {
        let y = y_for_value(config, rect, baseline);
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0_f32, palette::GRID),
        );
    }

    let mut line = Vec::new();
    sample_curve(curve, timeline, rect, config, &mut line);
    let fill_baseline = config
        .fill_baseline
        .map_or(rect.bottom(), |value| y_for_value(config, rect, value));
    crate::area::fill_polyline_area(
        &painter,
        &line,
        fill_baseline,
        Color32::from_rgba_unmultiplied(255, 154, 46, 20),
    );
    painter.add(egui::Shape::line(
        line,
        Stroke::new(2.0_f32, Color32::from_rgb(92, 72, 29)),
    ));
    for (index, point) in curve.points().iter().enumerate() {
        let center = egui::pos2(
            x_for_time(timeline, rect, point.time),
            y_for_value(config, rect, point.value),
        );
        let selected = selected.contains(&index);
        painter.circle(
            center,
            POINT_RADIUS,
            if selected {
                palette::ACCENT
            } else {
                Color32::from_rgb(214, 168, 58)
            },
            Stroke::new(
                1.5_f32,
                if selected {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(70, 52, 18)
                },
            ),
        );
    }
    if let Some(marquee) = state.marquee {
        let marquee = Rect::from_two_pos(marquee.origin, marquee.current).intersect(rect);
        painter.rect_filled(
            marquee,
            egui::CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(255, 210, 120, 28),
        );
        painter.rect_stroke(
            marquee,
            egui::CornerRadius::ZERO,
            Stroke::new(1.0_f32, palette::ACCENT),
            egui::StrokeKind::Inside,
        );
    }
}

fn sample_curve(
    curve: &Curve,
    timeline: TimelineGrid,
    rect: Rect,
    config: &LineEditorConfig,
    out: &mut Vec<Pos2>,
) {
    let points = curve.points();
    if points.is_empty() {
        return;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    out.push(egui::pos2(
        rect.left(),
        y_for_value(config, rect, first.value),
    ));
    for pair in points.windows(2) {
        let [left, right] = pair else {
            continue;
        };
        if left.time == right.time {
            // Vertical step: keep both endpoints so the line visibly jumps.
            let x = x_for_time(timeline, rect, left.time);
            out.push(egui::pos2(x, y_for_value(config, rect, left.value)));
            out.push(egui::pos2(x, y_for_value(config, rect, right.value)));
            continue;
        }
        for step in 0..=CURVE_SAMPLES {
            let ratio = step as f64 / CURVE_SAMPLES as f64;
            let time = TimeMus::new(
                ((left.time.as_f64() + (right.time.as_f64() - left.time.as_f64()) * ratio)
                    * 1_000_000.0)
                    .round() as i64,
                1_000_000,
            );
            let x = x_for_time(timeline, rect, time);
            let shaped = notwig_core::shape_ratio(ratio, left.curvature);
            let value = left.value + (right.value - left.value) * shaped;
            out.push(egui::pos2(x, y_for_value(config, rect, value)));
        }
    }
    out.push(egui::pos2(
        rect.right(),
        y_for_value(config, rect, last.value),
    ));
    out.dedup_by(|a, b| a.distance(*b) < 0.01);
}

fn apply_point_drag(
    drag: &mut PointDrag,
    pointer: Pos2,
    timeline: TimelineGrid,
    rect: Rect,
    config: &LineEditorConfig,
    fine: bool,
    curve: &mut Curve,
    selected: &mut BTreeSet<usize>,
    time_selection: &mut Option<RangeMus>,
) -> bool {
    let Some(primary) = drag.origin_curve.points().get(drag.primary) else {
        return false;
    };
    let raw_beats = (pointer.x - drag.origin_pointer.x) / timeline.pixels_per_beat;
    let was_shift = drag.time_drag.shift();
    let time_update = drag.time_drag.update(raw_beats, fine, 1.0);
    let origin_beats = primary.time.as_f64();
    let mut delta_beats = if time_update.shift_started {
        if was_shift {
            time_update.offset
        } else {
            drag.time_drag.set_base(drag.last_time_delta)
        }
    } else if fine {
        time_update.offset
    } else {
        let snapped = timeline.snap(beats_to_time(origin_beats + time_update.offset), false);
        snapped.as_f64() - origin_beats
    };
    let (min_delta, max_delta) = allowed_time_delta(&drag.origin_curve, &drag.selected);
    delta_beats = delta_beats.clamp(min_delta, max_delta);
    drag.last_time_delta = delta_beats;
    if let Some(origin) = drag.origin_time_selection {
        let delta = beats_to_time(delta_beats);
        *time_selection = RangeMus::new(origin.start + delta, origin.end + delta).ok();
    }
    let raw_value = f64::from(drag.origin_pointer.y - pointer.y);
    let value_update = drag
        .value_drag
        .update(raw_value as f32, fine, 1.0 / FINE_RATIO);
    let delta_value = value_update.offset / f64::from(rect.height()) * value_span(config);

    let mut tagged: Vec<(usize, CurvePoint)> = drag
        .origin_curve
        .points()
        .iter()
        .copied()
        .enumerate()
        .collect();
    for (index, point) in &mut tagged {
        if drag.selected.contains(index) {
            point.time = clamp_time(beats_to_time(point.time.as_f64() + delta_beats), config);
            point.value = (point.value + delta_value).clamp(config.value_min, config.value_max);
        }
    }
    tagged.sort_by_key(|(_, point)| point.time);
    let next_selected = tagged
        .iter()
        .enumerate()
        .filter(|(_, (origin, _))| drag.selected.contains(origin))
        .map(|(index, _)| index)
        .collect();
    let Ok(next) = Curve::from_points(tagged.into_iter().map(|(_, point)| point)) else {
        return false;
    };
    if next == *curve {
        return false;
    }
    *curve = next;
    *selected = next_selected;
    drag.changed = true;
    true
}

fn apply_segment_drag(
    drag: &mut SegmentDrag,
    pointer: Pos2,
    rect: Rect,
    config: &LineEditorConfig,
    fine: bool,
    curve: &mut Curve,
) -> bool {
    let mut points = drag.origin_curve.points().to_vec();
    let left = drag.left;
    let Some(right) = left.checked_add(1).filter(|index| *index < points.len()) else {
        return false;
    };
    let raw_value = drag.origin_pointer.y - pointer.y;
    let update = drag.value_drag.update(raw_value, fine, 1.0 / FINE_RATIO);
    let vertical = update.offset / f64::from(rect.height());
    match drag.mode {
        SegmentMode::Curvature => {
            points[left].curvature =
                (points[left].curvature + vertical * 4.0).clamp(MIN_CURVATURE, MAX_CURVATURE);
        }
        SegmentMode::Move => {
            let delta = vertical * value_span(config);
            points[left].value =
                (points[left].value + delta).clamp(config.value_min, config.value_max);
            points[right].value =
                (points[right].value + delta).clamp(config.value_min, config.value_max);
        }
    }
    let Ok(next) = Curve::from_points(points) else {
        return false;
    };
    if next == *curve {
        return false;
    }
    *curve = next;
    drag.changed = true;
    true
}

fn allowed_time_delta(curve: &Curve, selected: &BTreeSet<usize>) -> (f64, f64) {
    let mut min_delta = f64::NEG_INFINITY;
    let mut max_delta = f64::INFINITY;
    for (selected_index, selected_point) in curve
        .points()
        .iter()
        .enumerate()
        .filter(|(index, _)| selected.contains(index))
    {
        let beats = selected_point.time.as_f64();
        for (index, point) in curve.points().iter().enumerate() {
            if selected.contains(&index) {
                continue;
            }
            let candidate = point.time.as_f64();
            if candidate < beats {
                min_delta = min_delta.max(candidate - beats + TIME_EPSILON);
            } else if candidate > beats {
                max_delta = max_delta.min(candidate - beats - TIME_EPSILON);
            } else if index < selected_index {
                // Keep the stable order of points that share one time.
                min_delta = min_delta.max(0.0);
            } else {
                max_delta = max_delta.min(0.0);
            }
        }
    }
    (min_delta, max_delta)
}

fn add_point(curve: &mut Curve, time: TimeMus, value: f64) -> Option<usize> {
    let mut tagged: Vec<(bool, CurvePoint)> = curve
        .points()
        .iter()
        .copied()
        .map(|point| (false, point))
        .collect();
    tagged.push((true, CurvePoint::new(time, value)));
    tagged.sort_by_key(|(_, point)| point.time);
    let index = tagged.iter().position(|(added, _)| *added)?;
    let next = Curve::from_points(tagged.into_iter().map(|(_, point)| point)).ok()?;
    *curve = next;
    Some(index)
}

fn marquee_selection(
    curve: &Curve,
    timeline: TimelineGrid,
    rect: Rect,
    config: &LineEditorConfig,
    marquee: &MarqueeDrag,
) -> BTreeSet<usize> {
    let area = Rect::from_two_pos(marquee.origin, marquee.current);
    curve
        .points()
        .iter()
        .enumerate()
        .filter(|(_, point)| {
            let pos = egui::pos2(
                x_for_time(timeline, rect, point.time),
                y_for_value(config, rect, point.value),
            );
            area.contains(pos)
        })
        .map(|(index, _)| index)
        .collect()
}

fn marquee_time_selection(
    curve: &Curve,
    timeline: TimelineGrid,
    rect: Rect,
    marquee: &MarqueeDrag,
    selected: &BTreeSet<usize>,
    bypass: bool,
) -> Option<RangeMus> {
    let mut start = timeline
        .snap(time_for_x(timeline, rect, marquee.origin.x), bypass)
        .as_f64();
    let mut end = timeline
        .snap(time_for_x(timeline, rect, marquee.current.x), bypass)
        .as_f64();
    if start > end {
        std::mem::swap(&mut start, &mut end);
    }
    for index in selected {
        if let Some(point) = curve.points().get(*index) {
            start = start.min(point.time.as_f64());
            end = end.max(point.time.as_f64());
        }
    }
    RangeMus::new(beats_to_time(start), beats_to_time(end)).ok()
}

fn line_hit(
    curve: &Curve,
    timeline: TimelineGrid,
    rect: Rect,
    config: &LineEditorConfig,
    pointer: Pos2,
) -> bool {
    if curve.is_empty() {
        return config.baseline.is_some_and(|baseline| {
            (pointer.y - y_for_value(config, rect, baseline)).abs() <= LINE_HIT_RADIUS
        });
    }
    let mut line = Vec::new();
    sample_curve(curve, timeline, rect, config, &mut line);
    line.windows(2).any(|pair| {
        let [a, b] = pair else {
            return false;
        };
        distance_to_segment(pointer, *a, *b) <= LINE_HIT_RADIUS
    })
}

fn distance_to_segment(point: Pos2, a: Pos2, b: Pos2) -> f32 {
    let segment = b - a;
    let length_sq = segment.length_sq();
    if length_sq <= f32::EPSILON {
        return (point - a).length();
    }
    let t = ((point - a).dot(segment) / length_sq).clamp(0.0, 1.0);
    (point - (a + segment * t)).length()
}

fn point_index_at(
    curve: &Curve,
    timeline: TimelineGrid,
    rect: Rect,
    config: &LineEditorConfig,
    pointer: Pos2,
) -> Option<usize> {
    curve
        .points()
        .iter()
        .enumerate()
        .filter_map(|(index, point)| {
            let center = egui::pos2(
                x_for_time(timeline, rect, point.time),
                y_for_value(config, rect, point.value),
            );
            let distance = (center - pointer).length();
            (distance <= POINT_HIT_RADIUS).then_some((index, distance))
        })
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(index, _)| index)
}

fn segment_left_at(curve: &Curve, timeline: TimelineGrid, rect: Rect, x: f32) -> Option<usize> {
    let points = curve.points();
    if points.len() < 2 {
        return None;
    }
    for (index, pair) in points.windows(2).enumerate() {
        let x0 = x_for_time(timeline, rect, pair[0].time);
        let x1 = x_for_time(timeline, rect, pair[1].time);
        if x >= x0.min(x1) && x <= x0.max(x1) {
            return Some(index);
        }
    }
    let first_x = x_for_time(timeline, rect, points[0].time);
    if x < first_x {
        Some(0)
    } else {
        Some(points.len() - 2)
    }
}

fn drag_start_pos(ui: &egui::Ui, response: &egui::Response) -> Option<Pos2> {
    ui.input(|input| input.pointer.press_origin())
        .or_else(|| response.interact_pointer_pos())
}

fn x_for_time(timeline: TimelineGrid, rect: Rect, time: TimeMus) -> f32 {
    timeline.x_for_beat(time, rect.left())
}

fn time_for_x(timeline: TimelineGrid, rect: Rect, x: f32) -> TimeMus {
    timeline.beat_for_x(x, rect.left())
}

fn y_for_value(config: &LineEditorConfig, rect: Rect, value: f64) -> f32 {
    let span = value_span(config);
    rect.bottom() - ((value - config.value_min) / span) as f32 * rect.height()
}

fn value_for_y(config: &LineEditorConfig, rect: Rect, y: f32) -> f64 {
    let ratio = f64::from((rect.bottom() - y) / rect.height()).clamp(0.0, 1.0);
    (config.value_min + ratio * value_span(config)).clamp(config.value_min, config.value_max)
}

fn value_span(config: &LineEditorConfig) -> f64 {
    (config.value_max - config.value_min).max(f64::EPSILON)
}

fn clamp_time(time: TimeMus, config: &LineEditorConfig) -> TimeMus {
    let mut beats = time.as_f64();
    if let Some(min) = config.min_time {
        beats = beats.max(min.as_f64());
    }
    if let Some(max) = config.max_time {
        beats = beats.min(max.as_f64());
    }
    beats_to_time(beats)
}
