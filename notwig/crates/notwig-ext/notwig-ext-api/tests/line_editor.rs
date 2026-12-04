use std::collections::BTreeSet;

use egui::{Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use notwig_core::{Curve, CurvePoint, TimeMus};
use notwig_ext_api::line_editor::test_api::{LineEditorConfig, LineEditorState, show};
use notwig_ext_api::timeline_grid::TimelineGrid;

const PPB: f32 = 80.0;
const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 400.0;

fn grid() -> TimelineGrid {
    TimelineGrid {
        start: TimeMus::zero(),
        pixels_per_beat: PPB,
        bar_length: TimeMus::new(4, 1),
        beat_length: TimeMus::new(1, 1),
        step: TimeMus::new(1, 1),
        snap_enabled: true,
    }
}

fn config() -> LineEditorConfig {
    LineEditorConfig {
        value_min: 0.0,
        value_max: 1.0,
        baseline: Some(0.5),
        fill_baseline: None,
        min_time: Some(TimeMus::zero()),
        max_time: Some(TimeMus::new(8, 1)),
        format_value: None,
    }
}

fn screen() -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, HEIGHT))
}

fn run(
    ctx: &egui::Context,
    curve: &mut Curve,
    selected: &mut BTreeSet<usize>,
    time_selection: &mut Option<notwig_core::RangeMus>,
    state: &mut LineEditorState,
    events: Vec<Event>,
    modifiers: Modifiers,
) {
    run_at(
        ctx,
        curve,
        selected,
        time_selection,
        state,
        events,
        modifiers,
        None,
    );
}

fn run_at(
    ctx: &egui::Context,
    curve: &mut Curve,
    selected: &mut BTreeSet<usize>,
    time_selection: &mut Option<notwig_core::RangeMus>,
    state: &mut LineEditorState,
    events: Vec<Event>,
    modifiers: Modifiers,
    time: Option<f64>,
) {
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            time,
            modifiers,
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    let _ = show(
                        ui,
                        screen(),
                        Id::new("line-editor-test"),
                        grid(),
                        &config(),
                        curve,
                        selected,
                        time_selection,
                        state,
                    );
                });
        },
    );
}

fn pointer(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    }
}

fn beat(micro: i64) -> TimeMus {
    TimeMus::new(micro, 1)
}

fn point_at(time: i64, value: f64) -> CurvePoint {
    CurvePoint::new(beat(time), value)
}

fn point_curve() -> Curve {
    Curve::from_points([point_at(2, 0.2), point_at(6, 0.8)]).unwrap()
}

fn position(time: f64, value: f64) -> Pos2 {
    Pos2::new((time as f32) * PPB, HEIGHT - (value as f32) * HEIGHT)
}

#[test]
fn click_adds_a_snapped_point() {
    let ctx = egui::Context::default();
    let mut curve = Curve::new();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let pos = position(2.2, 0.5);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(pos)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(pos, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(pos, false)],
        Modifiers::NONE,
    );
    assert_eq!(curve.points().len(), 1);
    assert_eq!(curve.points()[0].time, beat(2));
    assert!((curve.points()[0].value - 0.5).abs() < 1e-9);
    assert_eq!(selected.len(), 1);
}

#[test]
fn dragging_a_point_moves_time_and_value() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    let end = position(3.1, 0.3);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::NONE,
    );
    let moved = curve.points()[0];
    assert_eq!(moved.time, beat(3));
    assert!((moved.value - 0.3).abs() < 1e-9);
}

#[test]
fn dragging_a_point_moves_the_time_selection_by_the_same_delta() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection =
        Some(notwig_core::RangeMus::new(beat(1), beat(2)).expect("initial time selection"));
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    let end = position(3.1, 0.3);
    for event in [
        Event::PointerMoved(start),
        pointer(start, true),
        Event::PointerMoved(end),
        pointer(end, false),
    ] {
        run(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![event],
            Modifiers::NONE,
        );
    }
    assert_eq!(curve.points()[0].time, beat(3));
    assert_eq!(
        time_selection,
        Some(notwig_core::RangeMus::new(beat(2), beat(3)).expect("shifted time selection"))
    );
}

#[test]
fn shift_drag_uses_fine_time_and_value() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    let end = position(2.1, 0.3);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::SHIFT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::SHIFT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::SHIFT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::SHIFT,
    );
    let moved = curve.points()[0];
    assert!((moved.time.as_f64() - 2.1).abs() < 1e-6);
    assert!((moved.value - 0.2125).abs() < 1e-9);
}

#[test]
fn option_drag_bends_the_segment() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(4.0, 0.5);
    let end = position(4.0, 0.625);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::ALT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::ALT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::ALT,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::ALT,
    );
    assert!(curve.points()[0].curvature > 0.0);
    assert!(curve.points()[0].curvature <= 1.0);
}

#[test]
fn command_drag_moves_both_segment_points() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(4.0, 0.5);
    let end = position(4.0, 0.625);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::COMMAND,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::COMMAND,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::COMMAND,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::COMMAND,
    );
    assert!((curve.points()[0].value - 0.325).abs() < 1e-9);
    assert!((curve.points()[1].value - 0.925).abs() < 1e-9);
}

#[test]
fn marquee_selects_points_inside_the_rectangle() {
    let ctx = egui::Context::default();
    let mut curve =
        Curve::from_points([point_at(2, 0.2), point_at(4, 0.8), point_at(6, 0.5)]).unwrap();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = Pos2::new(1.0, HEIGHT - 1.0);
    let end = Pos2::new(4.2 * PPB, 1.0);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::NONE,
    );
    assert!(selected.contains(&0));
    assert!(selected.contains(&1));
    assert!(!selected.contains(&2));
    assert_eq!(
        time_selection,
        Some(notwig_core::RangeMus::new(beat(0), beat(4)).expect("marquee time selection"))
    );
}

#[test]
fn dragging_a_point_stays_attached_across_frames() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::NONE,
    );
    for step in 1..=4 {
        let end = position(2.0 + f64::from(step) * 0.25, 0.2 + f64::from(step) * 0.05);
        run(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![Event::PointerMoved(end)],
            Modifiers::NONE,
        );
    }
    let end = position(3.0, 0.4);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::NONE,
    );
    assert_eq!(curve.points()[0].time, beat(3));
    assert!((curve.points()[0].value - 0.4).abs() < 1e-9);
}

#[test]
fn double_clicking_a_point_removes_it() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run_at(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
        Some(0.0),
    );
    let pos = position(2.0, 0.2);
    let mut t = 0.1;
    for _ in 0..2 {
        run_at(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![Event::PointerMoved(pos)],
            Modifiers::NONE,
            Some(t),
        );
        t += 0.1;
        run_at(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![pointer(pos, true)],
            Modifiers::NONE,
            Some(t),
        );
        t += 0.1;
        run_at(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![pointer(pos, false)],
            Modifiers::NONE,
            Some(t),
        );
        t += 0.1;
    }
    assert_eq!(curve.points().len(), 1);
    assert_eq!(curve.points()[0].time, beat(6));
}

#[test]
fn clicking_the_line_adds_and_drags_a_point_immediately() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let press = position(4.0, 0.5);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(press)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(press, true)],
        Modifiers::NONE,
    );
    assert_eq!(curve.points().len(), 3);
    assert_eq!(curve.points()[1].time, beat(4));

    let end = position(5.0, 0.6);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::NONE,
    );
    let moved = curve
        .points()
        .iter()
        .find(|point| point.time == beat(5))
        .expect("the dragged point should land at beat 5");
    assert!(
        (moved.value - 0.6).abs() < 1e-6,
        "moved value {}",
        moved.value
    );
}

#[test]
fn release_applies_the_final_pointer_position() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(position(3.0, 0.3))],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(position(4.0, 0.4), false)],
        Modifiers::NONE,
    );
    assert_eq!(curve.points()[0].time, beat(4));
    assert!((curve.points()[0].value - 0.4).abs() < 1e-6);
}

#[test]
fn points_at_the_same_time_move_independently() {
    let ctx = egui::Context::default();
    let mut curve =
        Curve::from_points([point_at(2, 0.2), point_at(2, 0.8), point_at(6, 0.5)]).unwrap();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.8);
    let end = position(3.0, 0.9);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(start)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(start, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(end)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(end, false)],
        Modifiers::NONE,
    );
    assert_eq!(selected.len(), 1);
    assert_eq!(curve.points_at(beat(2)).len(), 1);
    assert_eq!(curve.points_at(beat(2))[0].value, 0.2);
    assert_eq!(curve.points_at(beat(3))[0].value, 0.9);
}

#[test]
fn clicking_off_the_curve_does_not_add_a_point() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let empty = position(0.5, 0.9);
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![Event::PointerMoved(empty)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(empty, true)],
        Modifiers::NONE,
    );
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        vec![pointer(empty, false)],
        Modifiers::NONE,
    );
    assert_eq!(curve.points().len(), 2);
    assert!(selected.is_empty());
}

#[test]
fn points_cannot_be_dragged_past_their_neighbors() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::new();
    let mut time_selection = None;
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let start = position(2.0, 0.2);
    let end = position(7.0, 0.2);
    for (event, modifiers) in [
        (Event::PointerMoved(start), Modifiers::NONE),
        (pointer(start, true), Modifiers::NONE),
        (Event::PointerMoved(end), Modifiers::NONE),
        (pointer(end, false), Modifiers::NONE),
    ] {
        run(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![event],
            modifiers,
        );
    }
    let moved = curve
        .points()
        .iter()
        .find(|point| (point.value - 0.2).abs() < 1e-9)
        .expect("moved point");
    assert!(moved.time < beat(6), "moved time was {:?}", moved.time);
}

#[test]
fn clicking_empty_curve_area_shrinks_the_time_selection() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::from([0]);
    let mut time_selection =
        Some(notwig_core::RangeMus::new(beat(1), beat(5)).expect("initial time selection"));
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let empty = position(0.5, 0.9);
    for event in [
        Event::PointerMoved(empty),
        pointer(empty, true),
        pointer(empty, false),
    ] {
        run(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![event],
            Modifiers::NONE,
        );
    }
    let range = time_selection.expect("click should leave a time selection");
    assert_eq!(range.start, range.end);
    assert!(selected.is_empty());
}

#[test]
fn a_new_point_fits_the_time_selection_to_itself() {
    let ctx = egui::Context::default();
    let mut curve = point_curve();
    let mut state = LineEditorState::default();
    let mut selected = BTreeSet::from([0]);
    let mut time_selection =
        Some(notwig_core::RangeMus::new(beat(1), beat(5)).expect("initial time selection"));
    run(
        &ctx,
        &mut curve,
        &mut selected,
        &mut time_selection,
        &mut state,
        Vec::new(),
        Modifiers::NONE,
    );
    let point = position(4.0, 0.5);
    for event in [Event::PointerMoved(point), pointer(point, true)] {
        run(
            &ctx,
            &mut curve,
            &mut selected,
            &mut time_selection,
            &mut state,
            vec![event],
            Modifiers::NONE,
        );
    }
    let range = time_selection.expect("new point should set a time selection");
    assert_eq!(range.start, beat(4));
    assert_eq!(range.end, beat(4));
    assert_eq!(selected.len(), 1);
}
