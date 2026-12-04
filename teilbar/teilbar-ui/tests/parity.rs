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

#[test]
fn button_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            egui_size = Some(ui.add(egui::Button::new("Save")).rect.size());
        });
    });

    let mut ui = root();
    let response = ui.button("Save");
    assert_eq!(response.rect.size(), egui_size.expect("egui button"));
}

#[test]
fn label_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            egui_size = Some(ui.label("Hello").rect.size());
        });
    });

    let mut ui = root();
    ui.label("Hello");
    let scene = ui.scene(egui::vec2(400.0, 300.0));
    assert_eq!(scene.root.rect.size(), egui_size.expect("egui label"));
}

#[test]
fn separator_uses_egui_spacing() {
    let mut ui = root();
    let response = ui.separator();
    assert_eq!(response.rect.height(), 6.0);
}

#[test]
fn progress_bar_uses_egui_interact_height() {
    let mut ui = root();
    let response = ui.progress_bar("progress", 0.5, 200.0);
    assert_eq!(
        response.rect.height(),
        ui.style().egui_style.spacing.interact_size.y
    );
}

#[test]
fn spinner_uses_requested_size() {
    let mut ui = root();
    let response = ui.spinner("spinner", 18.0);
    assert_eq!(response.rect.size(), egui::vec2(18.0, 18.0));
}

#[test]
fn checkbox_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            let mut checked = false;
            egui_size = Some(
                ui.add(egui::Checkbox::new(&mut checked, "Check"))
                    .rect
                    .size(),
            );
        });
    });

    let mut ui = root();
    let mut checked = false;
    let response = ui.checkbox("check", "Check", &mut checked);
    assert_eq!(response.rect.size(), egui_size.expect("egui checkbox"));
}

#[test]
fn radio_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            egui_size = Some(ui.add(egui::RadioButton::new(false, "Radio")).rect.size());
        });
    });

    let mut ui = root();
    let response = ui.radio_button("radio", "Radio", false);
    assert_eq!(response.rect.size(), egui_size.expect("egui radio"));
}

#[test]
fn slider_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            let mut value = 0.5_f32;
            egui_size = Some(
                ui.add(egui::Slider::new(&mut value, 0.0..=1.0).show_value(false))
                    .rect
                    .size(),
            );
        });
    });

    let mut ui = root();
    let mut value = 0.5_f32;
    let response = ui.slider("slider", &mut value, 0.0, 1.0, 0.0);
    assert_eq!(response.rect.size(), egui_size.expect("egui slider"));
}

#[test]
fn text_edit_size_matches_egui_default() {
    update_assets(default_assets(1.0));
    let context = egui::Context::default();
    context.set_pixels_per_point(1.0);
    let mut egui_size = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            let mut text = String::new();
            egui_size = Some(ui.add(egui::TextEdit::singleline(&mut text)).rect.size());
        });
    });

    let mut ui = root();
    let mut text = String::new();
    let response = ui.text_edit_singleline("edit", &mut text);
    assert_eq!(response.rect.size(), egui_size.expect("egui text edit"));
}

#[test]
fn truncate_wrap_mode_adds_an_ellipsis() {
    use teilbar_ui::TextWrapMode;
    use teilbar_ui::ui_layout::PlacedKind;

    let mut ui = root();
    ui.set_wrap_mode(TextWrapMode::Truncate);
    ui.set_max_width(80.0);
    let text = "This is a very long label that will not fit";
    ui.label(text);

    let scene = ui.scene(egui::vec2(80.0, 20.0));
    let PlacedKind::Label { text: shown, .. } = &scene.root.kind else {
        panic!("expected a label");
    };
    assert!(shown.ends_with('…'));
    assert!(shown.len() < text.len());
}

#[test]
fn widget_trait_helpers_apply_temporary_state() {
    let mut ui = root();

    let disabled = ui.add_enabled(false, "disabled");
    assert!(!disabled.enabled());
    assert!(ui.is_enabled());

    let hidden = ui.add_visible(false, "hidden");
    assert!(!hidden.enabled());
    assert!(ui.is_visible());

    let sized = ui.add_sized(egui::vec2(60.0, 20.0), "sized");
    assert!(sized.rect.width() <= 60.0);

    let placed = ui.place(
        Rect::from_min_size(Pos2::new(10.0, 10.0), egui::vec2(50.0, 20.0)),
        "placed",
    );
    assert_eq!(placed.rect.left(), 10.0);

    let closure = ui.add(|ui: &mut UiBuilder| ui.button("closure"));
    assert_ne!(closure.id(), "");
}

#[test]
fn scroll_with_delta_moves_the_scroll_area() {
    let mut ui = root();
    let mut offset = egui::Vec2::ZERO;
    ui.scroll_with_delta(egui::vec2(0.0, 20.0));
    ui.scroll_area("scroll", &mut offset, 50.0, |ui| {
        for _ in 0..10 {
            ui.spacer(egui::vec2(100.0, 20.0));
        }
    });
    assert!(offset.y > 0.0);
}

#[test]
fn image_menu_button_opens_a_menu() {
    let mut ui = root();
    let mut open = true;
    let response = ui.menu_image_text_button(
        "image-menu",
        "icon",
        "Open",
        egui::vec2(18.0, 18.0),
        &mut open,
        |ui| {
            ui.label("item");
        },
    );
    assert!(response.rect.width() > 0.0);
}

#[test]
fn drag_and_drop_carries_a_serializable_payload() {
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(100.0, 100.0));
    let source_input = UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_pressed: true,
        pointer_down: true,
        ..UiInput::default()
    };
    let mut source = UiBuilder::new(rect, source_input);
    let response = source.dnd_drag_source("source", &42_u32, |ui| {
        ui.spacer(egui::vec2(20.0, 20.0));
    });
    assert!(response.drag_started());
    let bytes = source.take_dnd_payload().expect("drag payload");

    let drop_input = UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_released: true,
        active_id: Some("target".to_owned()),
        drag_payload: Some(bytes),
        ..UiInput::default()
    };
    let mut target = UiBuilder::new(rect, drop_input);
    let (_, payload) = target.dnd_drop_zone("target", |ui| {
        ui.spacer(egui::vec2(20.0, 20.0));
    });
    let value = teilbar_ui::bitcode::deserialize::<u32>(&payload.expect("dropped payload"))
        .expect("decoded payload");
    assert_eq!(value, 42);
}
