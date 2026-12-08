use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::UiBuilder;

fn root(size: egui::emath::Vec2) -> UiBuilder {
    UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, size),
        notwig_ext_api::UiInput::default(),
    )
}

#[test]
fn child_is_constrained_and_parent_adds_its_size() {
    let mut parent = root(vec2(200.0, 100.0));
    let mut child = parent.child();
    child.spacer(vec2(80.0, 40.0));
    let child_size = child.size();
    assert_eq!(child_size, vec2(80.0, 40.0));

    parent.add(child);
    assert_eq!(parent.size(), vec2(80.0, 40.0));
}

#[test]
fn nested_children_expand_the_parent() {
    let mut parent = root(vec2(100.0, 100.0));
    let mut child = parent.child();
    let mut grandchild = child.child();
    grandchild.spacer(vec2(120.0, 30.0));
    child.add(grandchild);
    parent.add(child);

    assert_eq!(parent.size(), vec2(120.0, 30.0));
}

#[test]
fn labels_use_the_guest_layout_engine() {
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Child");
    assert!(builder.size().x > 0.0);
    assert!(builder.size().y > 0.0);
}

#[test]
fn builder_round_trips_through_bitcode() {
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Before");
    let child = builder.child();
    let encoded = bitcode::serialize(&(builder, child)).unwrap();
    let (mut builder, child): (UiBuilder, UiBuilder) = bitcode::deserialize(&encoded).unwrap();
    builder.add(child);
    builder.label("After");
    assert!(builder.size().y > 0.0);
}

#[test]
fn column_and_row_layout_children_into_the_parent() {
    let mut parent = root(vec2(200.0, 200.0));
    let mut column = parent.column(4.0, notwig_ui::ui_layout::Padding::same(2.0));
    column.label("A");
    let mut row = column.row(3.0, notwig_ui::ui_layout::Padding::ZERO);
    row.spacer(vec2(10.0, 10.0));
    row.spacer(vec2(20.0, 10.0));
    column.add(row);
    parent.add(column);
    let size = parent.size();
    assert!(size.x >= 32.0);
    assert!(size.y >= 24.0);
}

#[test]
fn assets_update_the_guest_layout_engine() {
    let assets = notwig_ext_api::UiAssets {
        version: 1,
        pixels_per_point: 1.0,
        theme: notwig_ext_api::Theme::default(),
        fonts: Vec::new(),
        families: Vec::new(),
    };
    notwig_ext_api::update_assets(assets);
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Assets");
    assert!(builder.size().x > 0.0);
}

#[test]
fn child_clones_the_parent_input() {
    let input = notwig_ext_api::UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        shift: true,
        ..Default::default()
    };
    let parent = UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)),
        input.clone(),
    );
    let child = parent.child();
    assert_eq!(child.input(), &input);
}

#[test]
fn button_reports_press_and_records_an_action() {
    let input = notwig_ext_api::UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_pressed: true,
        ..Default::default()
    };
    let mut builder = UiBuilder::new(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)), input);
    let response = builder.button("Play");
    assert!(response.pressed());
    assert_eq!(response.id(), "Play");
    assert_eq!(
        builder.actions(),
        &[notwig_ext_api::UiAction {
            id: "Play".into(),
            payload: None,
        }]
    );
}

#[test]
fn child_actions_propagate_when_added() {
    let input = notwig_ext_api::UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_pressed: true,
        ..Default::default()
    };
    let mut parent = UiBuilder::new(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)), input);
    let mut child = parent.child();
    child.button("Child");
    parent.add(child);
    assert_eq!(
        parent.actions(),
        &[notwig_ext_api::UiAction {
            id: "Child".into(),
            payload: None,
        }]
    );
}

#[test]
fn response_reports_release_click_and_focus() {
    let input = notwig_ext_api::UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_released: true,
        active_id: Some("Play".into()),
        focus_id: Some("Play".into()),
        ..Default::default()
    };
    let mut builder = UiBuilder::new(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)), input);
    let response = builder.button("Play");
    assert!(response.released());
    assert!(response.clicked());
    assert!(response.focused());
}

#[test]
fn response_reports_drag_capture_and_delta() {
    let input = notwig_ext_api::UiInput {
        pointer_pos: Some(Pos2::new(1.0, 1.0)),
        pointer_down: true,
        pointer_delta: vec2(6.0, -2.0),
        active_id: Some("Drag".into()),
        ..Default::default()
    };
    let mut builder = UiBuilder::new(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)), input);
    let response = builder.interact("Drag", vec2(40.0, 20.0));
    assert!(response.dragged());
    assert_eq!(response.drag_delta(), vec2(6.0, -2.0));
}

#[test]
fn cursor_and_focus_requests_propagate_from_children() {
    let mut parent = UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)),
        notwig_ext_api::UiInput::default(),
    );
    let mut child = parent.child();
    child.set_cursor_icon(notwig_ext_api::UiCursor::PointingHand);
    child.request_focus("Field");
    parent.add(child);
    assert_eq!(
        parent.take_cursor(),
        Some(notwig_ext_api::UiCursor::PointingHand)
    );
    assert_eq!(parent.take_focus_request(), Some("Field".into()));
}
