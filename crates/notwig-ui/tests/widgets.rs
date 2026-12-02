use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::widgets::{checkbox, drag_value, knob, slider, switch};
use notwig_ui::{UiBuilder, UiInput};

fn root(input: UiInput) -> UiBuilder {
    UiBuilder::new(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)), input)
}

#[test]
fn checkbox_toggles_when_pressed() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut checked = false;
    let response = checkbox(&mut ui, "check", "Enabled", &mut checked);
    assert!(response.pressed());
    assert!(checked);
}

#[test]
fn switch_toggles_when_pressed() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut on = false;
    let response = switch(&mut ui, "switch", "Power", &mut on);
    assert!(response.pressed());
    assert!(on);
}

#[test]
fn slider_updates_from_pointer_position() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(60.0, 9.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut value = 0.0_f32;
    let _ = slider(&mut ui, "slider", &mut value, 0.0, 100.0, 120.0);
    assert!((value - 50.0).abs() < 5.0, "value was {value}");
}

#[test]
fn drag_value_uses_pointer_delta() {
    let mut ui = root(UiInput {
        pointer_down: true,
        pointer_delta: vec2(10.0, 0.0),
        active_id: Some("drag".into()),
        ..Default::default()
    });
    let mut value = 0.0_f64;
    let _ = drag_value(&mut ui, "drag", &mut value, 0.5);
    assert!((value - 5.0).abs() < f64::EPSILON);
}

#[test]
fn knob_uses_vertical_drag() {
    let mut ui = root(UiInput {
        pointer_down: true,
        pointer_delta: vec2(0.0, -12.0),
        active_id: Some("knob".into()),
        ..Default::default()
    });
    let mut value = 0.0_f32;
    let _ = knob(&mut ui, "knob", &mut value, 0.0, 100.0);
    assert!((value - 10.0).abs() < 0.01, "value was {value}");
}

#[test]
fn text_edit_consumes_backspace_and_typed_text() {
    let mut ui = root(UiInput {
        focus_id: Some("field".into()),
        text: "x".into(),
        key_backspace: true,
        ..Default::default()
    });
    let mut text = "ab".to_string();
    let _ = notwig_ui::widgets::text_edit(&mut ui, "field", &mut text);
    assert_eq!(text, "ax");
}

#[test]
fn select_toggles_open_without_losing_layout() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut value = 0;
    let mut open = false;
    let _ = notwig_ui::widgets::select(&mut ui, "select", &mut value, &mut open, &["A", "B"]);
    assert!(open);
}

#[test]
fn tooltip_does_not_panic() {
    let mut ui = root(UiInput::default());
    let response = notwig_ui::Response {
        id: "x".into(),
        rect: Rect::from_min_size(Pos2::ZERO, vec2(10.0, 10.0)),
        hovered: true,
        pressed: false,
        released: false,
        clicked: false,
        drag_started: false,
        dragged: false,
        drag_stopped: false,
        focused: false,
        drag_delta: vec2(0.0, 0.0),
    };
    notwig_ui::widgets::tooltip(&mut ui, &response, "tip");
}

#[test]
fn scrollbar_updates_offset() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 120.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut offset = 0.0_f32;
    let _ = notwig_ui::widgets::scrollbar(&mut ui, "scroll", &mut offset, 100.0, 400.0, 200.0);
    assert!(offset > 0.0);
}

#[test]
fn window_draws_and_drags() {
    let mut ui = root(UiInput {
        pointer_down: true,
        pointer_delta: vec2(8.0, 4.0),
        active_id: Some("window.title".into()),
        ..Default::default()
    });
    let mut rect = Rect::from_min_size(Pos2::new(20.0, 20.0), vec2(200.0, 120.0));
    notwig_ui::widgets::window(&mut ui, "window", &mut rect, "Window", |ui| {
        ui.label("Body");
    });
    assert_eq!(rect.min, Pos2::new(28.0, 24.0));
}
