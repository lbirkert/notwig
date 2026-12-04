use egui::{Align2, Pos2, Rect};
use teilbar_ui::{
    Padding, PointerButton, Sense, Theme, UiBuilder, UiColor, UiInput, UiTextStyle, default_assets,
    ui_scope, update_assets,
};

fn root() -> UiBuilder {
    update_assets(default_assets(1.0));
    UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0)),
        UiInput::default(),
    )
}

#[test]
fn style_inherits_and_enabled_reaches_widgets() {
    let mut ui = root();
    let theme = Theme {
        text: UiColor::rgb(1, 2, 3),
        ..Theme::default()
    };
    ui.set_theme(theme);

    let child = ui.child();
    assert_eq!(child.style().body.color, theme.text);

    ui.style_mut().enabled = false;
    let response = ui.button("disabled");
    assert!(!response.enabled());
}

#[test]
fn columns_have_equal_widths() {
    let mut ui = root();
    ui_scope!(ui.columns(2, 10.0), {
        ui.spacer(egui::vec2(20.0, 10.0));
        ui.spacer(egui::vec2(20.0, 10.0));
    });

    let scene = ui.scene(egui::vec2(400.0, 100.0));
    assert_eq!(scene.root.children.len(), 2);
    let left = scene.root.children[0].rect.width();
    let right = scene.root.children[1].rect.width();
    assert!((left - right).abs() < 0.01);
}

#[test]
fn wrapped_rows_add_a_second_line() {
    let mut ui = root();
    ui_scope!(ui.horizontal_wrapped(0.0, Padding::ZERO), {
        for _ in 0..6 {
            ui.spacer(egui::vec2(100.0, 10.0));
        }
    });

    let scene = ui.scene(egui::vec2(250.0, 100.0));
    assert!(
        scene.size.y > 10.0,
        "wrapped row should grow vertically, got {}",
        scene.size.y
    );
}

#[test]
fn right_to_left_reverses_child_order() {
    let mut ui = root();
    ui_scope!(ui.right_to_left(0.0, Padding::ZERO), {
        ui.spacer(egui::vec2(20.0, 10.0));
        ui.spacer(egui::vec2(20.0, 10.0));
    });

    let scene = ui.scene(egui::vec2(200.0, 50.0));
    assert_eq!(scene.root.children.len(), 2);
    assert!(scene.root.children[0].rect.left() > scene.root.children[1].rect.left());
}

#[test]
fn secondary_click_uses_pointer_button() {
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 100.0));
    let input = UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_released: true,
        pointer_button_released: Some(PointerButton::Secondary),
        active_id: Some("target".to_owned()),
        ..UiInput::default()
    };
    let mut ui = UiBuilder::new(rect, input);

    let response = ui.interact("target", egui::vec2(10.0, 10.0));
    assert!(response.clicked());
    assert!(response.clicked_by(PointerButton::Secondary));
    assert!(response.secondary_clicked());
    assert!(!response.middle_clicked());
}

#[test]
fn interaction_sense_filters_verbs() {
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 100.0));
    let input = UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_pressed: true,
        pointer_down: true,
        ..UiInput::default()
    };
    let mut ui = UiBuilder::new(rect, input);

    let response = ui.interact_with_sense("hover", egui::vec2(10.0, 10.0), Sense::HOVER);
    assert!(response.hovered());
    assert!(!response.pressed());
    assert!(!response.clicked());
    assert_eq!(response.sense(), Sense::HOVER);
}

#[test]
fn paint_text_returns_a_measured_rect() {
    let mut ui = root();
    let rect = ui.text(
        Pos2::ZERO,
        Align2::LEFT_TOP,
        "hello",
        UiTextStyle::default(),
    );
    assert!(rect.width() > 0.0);
    assert!(rect.height() > 0.0);
}
