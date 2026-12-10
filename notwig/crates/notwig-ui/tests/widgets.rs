use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::widgets::{checkbox, drag_value, knob, slider, switch};
use teilbar_ui::{UiBuilder, UiInput};

fn root(input: UiInput) -> UiBuilder {
    notwig_ui::configure_defaults();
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
        ..Default::default()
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

#[test]
fn radio_button_reports_click_without_owning_the_selection() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(7.0, 12.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let response = notwig_ui::widgets::radio_button(&mut ui, "radio", "Choice", false);
    assert!(response.pressed());
}

#[test]
fn progress_bar_and_spinner_use_interact_sizes() {
    let mut ui = root(UiInput::default());
    let progress = notwig_ui::widgets::progress_bar(&mut ui, "progress", 0.5, 220.0);
    assert_eq!(progress.rect.height(), 24.0);
    let spinner = notwig_ui::widgets::spinner(&mut ui, "spinner", 24.0);
    assert_eq!(spinner.rect.size(), vec2(24.0, 24.0));
}

#[test]
#[allow(clippy::items_after_statements)]
fn selectable_label_carries_selected_state() {
    let mut ui = root(UiInput::default());
    let _ = notwig_ui::widgets::selectable_label(&mut ui, "selectable", "Selected", true);
    let scene = ui.scene(vec2(400.0, 300.0));
    fn selected(node: &notwig_ui::ui_layout::PlacedNode, id: &str) -> Option<bool> {
        if let notwig_ui::ui_layout::PlacedKind::Button {
            id: node_id,
            selected,
            ..
        } = &node.kind
            && node_id == id
        {
            return Some(*selected);
        }
        node.children.iter().find_map(|child| selected(child, id))
    }
    assert_eq!(selected(&scene.root, "selectable"), Some(true));
}

#[test]
#[allow(clippy::items_after_statements)]
fn collapsing_header_toggles_and_adds_content() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_released: true,
        active_id: Some("section".into()),
        ..Default::default()
    });
    let mut open = false;
    let _ = notwig_ui::widgets::collapsing_header(
        &mut ui,
        "section",
        "Section",
        &mut open,
        |content| content.label("Content"),
    );
    assert!(open);
    let scene = ui.scene(vec2(400.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    assert!(has_label(&scene.root, "Content"));
}

#[test]
fn combo_box_uses_the_shared_select_behavior() {
    let mut ui = root(UiInput::default());
    let mut value = 0;
    let mut open = false;
    let _ = notwig_ui::widgets::combo_box(&mut ui, "combo", &mut value, &mut open, &["One", "Two"]);
    assert_eq!(value, 0);
    assert!(!open);
}

#[test]
fn vertical_slider_uses_a_24_point_cross_axis() {
    let mut ui = root(UiInput::default());
    let mut value = 0.5;
    let response =
        notwig_ui::widgets::vertical_slider(&mut ui, "vertical", &mut value, 0.0, 1.0, 120.0);
    assert_eq!(response.rect.width(), 24.0);
    assert_eq!(response.rect.height(), 120.0);
}

#[test]
fn text_edit_moves_cursor_with_arrows() {
    let mut ui = root(UiInput {
        focus_id: Some("field".into()),
        key_left: true,
        ..Default::default()
    });
    ui.set_text_state(
        "field",
        notwig_ui::TextState {
            cursor: 2,
            anchor: None,
        },
    );
    let mut text = "abcd".to_string();
    let _ = notwig_ui::widgets::text_edit(&mut ui, "field", &mut text);
    assert_eq!(ui.text_state("field").cursor, 1);
    assert_eq!(text, "abcd");
}

#[test]
fn text_edit_selection_and_paste_replace_the_selection() {
    let mut ui = root(UiInput {
        focus_id: Some("field".into()),
        clipboard_paste: Some("XY".into()),
        ..Default::default()
    });
    ui.set_text_state(
        "field",
        notwig_ui::TextState {
            cursor: 1,
            anchor: Some(3),
        },
    );
    let mut text = "abcd".to_string();
    let _ = notwig_ui::widgets::text_edit(&mut ui, "field", &mut text);
    assert_eq!(text, "aXYd");
    assert_eq!(ui.text_state("field").cursor, 3);
}

#[test]
fn text_edit_copies_selection_to_the_clipboard() {
    let mut ui = root(UiInput {
        focus_id: Some("field".into()),
        clipboard_copy: true,
        ..Default::default()
    });
    ui.set_text_state(
        "field",
        notwig_ui::TextState {
            cursor: 1,
            anchor: Some(3),
        },
    );
    let mut text = "abcd".to_string();
    let _ = notwig_ui::widgets::text_edit(&mut ui, "field", &mut text);
    assert_eq!(ui.take_clipboard().as_deref(), Some("bc"));
}

fn find_button_rect(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> Option<Rect> {
    if let notwig_ui::ui_layout::PlacedKind::Button {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_button_rect(child, text))
}

#[test]
fn window_button_hit_rect_matches_painted_rect() {
    use std::cell::Cell;
    use std::rc::Rc;

    let mut rect = Rect::from_min_size(Pos2::new(100.0, 80.0), vec2(200.0, 150.0));
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::window(&mut ui, "win", &mut rect, "Title", |content| {
        let _ = content.button_with_id("close", "Close");
    });
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Close").expect("painted close button");

    let pressed = Rc::new(Cell::new(false));
    let pressed_inner = Rc::clone(&pressed);
    let mut ui = root(UiInput {
        pointer_pos: Some(painted.center()),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut rect = Rect::from_min_size(Pos2::new(100.0, 80.0), vec2(200.0, 150.0));
    notwig_ui::widgets::window(&mut ui, "win", &mut rect, "Title", |content| {
        let response = content.button_with_id("close", "Close");
        pressed_inner.set(response.pressed());
    });
    assert!(
        pressed.get(),
        "button hit rect does not follow the painted rect"
    );
}

#[test]
fn scroll_area_updates_offset_and_clips_content() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        scroll_delta: vec2(0.0, -30.0),
        ..Default::default()
    });
    let mut offset = vec2(0.0, 0.0);
    let response =
        notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 100.0, |content| {
            for index in 0..10 {
                content.label(format!("Item {index}"));
            }
        });
    assert_eq!(offset.y, 30.0);
    assert_eq!(response.rect.height(), 100.0);
    let scene = ui.scene(vec2(300.0, 300.0));
    assert!(scene.size.y <= 300.0);
}

#[test]
#[allow(clippy::items_after_statements)]
fn menu_button_opens_and_lays_out_items() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut open = false;
    let response = notwig_ui::widgets::menu_button(&mut ui, "menu", "Menu", &mut open, |content| {
        content.label("Item");
    });
    assert!(open);
    assert!(response.rect.height() >= 24.0);
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    assert!(has_label(&scene.root, "Item"));
}

#[test]
#[allow(clippy::items_after_statements)]
fn grid_places_cells_in_columns() {
    let mut ui = root(UiInput::default());
    let mut grid = ui.grid(2, vec2(6.0, 4.0));
    grid.label("A");
    grid.label("B");
    grid.label("C");
    grid.label("D");
    ui.add(grid);
    let scene = ui.scene(vec2(300.0, 300.0));
    let mut rects = Vec::new();
    fn collect(node: &notwig_ui::ui_layout::PlacedNode, rects: &mut Vec<Rect>) {
        if let notwig_ui::ui_layout::PlacedKind::Label { .. } = &node.kind {
            rects.push(node.rect);
        }
        for child in &node.children {
            collect(child, rects);
        }
    }
    collect(&scene.root, &mut rects);
    assert_eq!(rects.len(), 4);
    assert_eq!(rects[0].left(), rects[2].left());
    assert_eq!(rects[1].left(), rects[3].left());
    assert_eq!(rects[0].top(), rects[1].top());
    assert_eq!(rects[2].top(), rects[3].top());
    assert!(rects[2].top() > rects[0].top());
}

#[test]
fn resize_handle_requests_a_resize_cursor() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(2.0, 2.0)),
        ..Default::default()
    });
    let response = notwig_ui::widgets::resize_handle(&mut ui, "resize", vec2(12.0, 12.0));
    assert!(response.hovered());
    assert_eq!(ui.cursor(), Some(notwig_ui::UiCursor::ResizeHorizontal));
}

#[test]
fn text_edit_requests_a_text_cursor_on_hover() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(2.0, 2.0)),
        ..Default::default()
    });
    let mut text = String::new();
    let _ = notwig_ui::widgets::text_edit(&mut ui, "text", &mut text);
    assert_eq!(ui.cursor(), Some(notwig_ui::UiCursor::Text));
}

#[test]
fn focusables_are_collected_in_build_order() {
    let mut ui = root(UiInput::default());
    let _ = ui.button_with_id("first", "First");
    let _ = ui.button_with_id("second", "Second");
    assert_eq!(ui.focusables(), ["first", "second"]);
}

#[test]
fn space_activates_a_focused_button() {
    let mut ui = root(UiInput {
        focus_id: Some("action".into()),
        key_space: true,
        ..Default::default()
    });
    let response = ui.button_with_id("action", "Action");
    assert!(response.pressed());
    assert!(response.clicked());
    assert_eq!(
        ui.actions().last().map(|action| action.id.as_str()),
        Some("action")
    );
}

#[test]
fn arrow_keys_move_a_focused_slider() {
    let mut ui = root(UiInput {
        focus_id: Some("slider".into()),
        key_right: true,
        ..Default::default()
    });
    let mut value = 0.5;
    let _ = notwig_ui::widgets::slider(&mut ui, "slider", &mut value, 0.0, 1.0, 120.0);
    assert!((value - 0.51).abs() < 0.0001, "value was {value}");
}

#[test]
#[allow(clippy::items_after_statements)]
fn text_edit_hint_is_carried_to_the_scene() {
    let mut ui = root(UiInput::default());
    let mut text = String::new();
    let _ = notwig_ui::widgets::text_edit_hint(&mut ui, "hint", &mut text, "Search");
    let scene = ui.scene(vec2(300.0, 300.0));
    fn find(node: &notwig_ui::ui_layout::PlacedNode) -> Option<&str> {
        if let notwig_ui::ui_layout::PlacedKind::TextEdit { hint, .. } = &node.kind {
            return hint.as_deref();
        }
        node.children.iter().find_map(find)
    }
    assert_eq!(find(&scene.root), Some("Search"));
}

#[test]
#[allow(clippy::items_after_statements)]
fn password_edit_keeps_raw_text_and_marks_the_node() {
    let mut ui = root(UiInput::default());
    let mut text = "secret".to_string();
    let _ = notwig_ui::widgets::text_edit_password(&mut ui, "password", &mut text);
    assert_eq!(text, "secret");
    let scene = ui.scene(vec2(300.0, 300.0));
    fn is_password(node: &notwig_ui::ui_layout::PlacedNode) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::TextEdit { password, .. } = &node.kind {
            return *password;
        }
        node.children.iter().any(is_password)
    }
    assert!(is_password(&scene.root));
}

#[test]
#[allow(clippy::items_after_statements)]
fn image_button_paints_a_texture_shape() {
    let mut ui = root(UiInput::default());
    let _ = notwig_ui::widgets::image_button(&mut ui, "image", "texture", vec2(40.0, 40.0));
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_image(node: &notwig_ui::ui_layout::PlacedNode) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Shape {
            shape: notwig_ui::ui_layout::UiShape::Image { .. },
        } = &node.kind
        {
            return true;
        }
        node.children.iter().any(has_image)
    }
    assert!(has_image(&scene.root));
}

#[test]
#[allow(clippy::items_after_statements)]
fn color_edit_button_toggles_and_opens_sliders() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut color = notwig_ui::ui_layout::UiColor::rgb(10, 20, 30);
    let mut open = false;
    let _ = notwig_ui::widgets::color_edit_button(&mut ui, "color", &mut color, &mut open);
    assert!(open);
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_slider(node: &notwig_ui::ui_layout::PlacedNode) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Shape { .. } = &node.kind {
            return true;
        }
        node.children.iter().any(has_slider)
    }
    assert!(has_slider(&scene.root));
}

#[test]
#[allow(clippy::items_after_statements)]
fn tooltip_adds_a_framed_overlay_on_hover() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 5.0)),
        ..Default::default()
    });
    let response = ui.interact("hover", vec2(20.0, 20.0));
    notwig_ui::widgets::tooltip(&mut ui, &response, "Tip");
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    assert!(has_label(&scene.root, "Tip"));
}

#[test]
#[allow(clippy::items_after_statements)]
fn popup_adds_content_when_open() {
    let mut ui = root(UiInput::default());
    let mut open = true;
    notwig_ui::widgets::popup(
        &mut ui,
        "popup",
        Rect::from_min_size(Pos2::new(10.0, 10.0), vec2(40.0, 20.0)),
        &mut open,
        140.0,
        |content| content.label("Popup item"),
    );
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    assert!(has_label(&scene.root, "Popup item"));
}

#[test]
#[allow(clippy::items_after_statements)]
fn modal_draws_a_dim_layer_and_window() {
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::modal(
        &mut ui,
        "modal",
        Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)),
        vec2(240.0, 160.0),
        "Confirm",
        |content| content.label("Body"),
    );
    let scene = ui.scene(vec2(400.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    assert!(has_label(&scene.root, "Confirm"));
    assert!(has_label(&scene.root, "Body"));
}

#[test]
#[allow(clippy::items_after_statements)]
fn area_and_panels_place_content() {
    let mut ui = root(UiInput::default());
    let _ = notwig_ui::widgets::area(
        &mut ui,
        "area",
        Rect::from_min_size(Pos2::new(20.0, 20.0), vec2(80.0, 40.0)),
        |content| content.label("Area"),
    );
    let _ = notwig_ui::widgets::side_panel(
        &mut ui,
        "side",
        Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0)),
        80.0,
        |content| content.label("Side"),
    );
    let _ = notwig_ui::widgets::top_panel(
        &mut ui,
        "top",
        Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0)),
        30.0,
        |content| content.label("Top"),
    );
    let _ = notwig_ui::widgets::central_panel(
        &mut ui,
        "central",
        Rect::from_min_size(Pos2::new(80.0, 30.0), vec2(220.0, 170.0)),
        |content| content.label("Central"),
    );
    let scene = ui.scene(vec2(300.0, 300.0));
    fn has_label(node: &notwig_ui::ui_layout::PlacedNode, text: &str) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Label {
            text: node_text, ..
        } = &node.kind
            && node_text == text
        {
            return true;
        }
        node.children.iter().any(|child| has_label(child, text))
    }
    for text in ["Area", "Side", "Top", "Central"] {
        assert!(has_label(&scene.root, text), "missing {text}");
    }
}

#[test]
fn widget_info_records_type_label_and_selection() {
    let mut ui = root(UiInput::default());
    let mut checked = true;
    let _ = notwig_ui::widgets::checkbox(&mut ui, "check", "Enabled", &mut checked);
    let info = ui
        .widget_infos()
        .iter()
        .find(|info| info.id == "check")
        .expect("checkbox info");
    assert_eq!(info.widget_type, notwig_ui::WidgetType::Checkbox);
    assert_eq!(info.label.as_deref(), Some("Enabled"));
    assert_eq!(info.selected, Some(true));
    assert!(info.enabled);
}

#[test]
fn character_limit_stops_input_at_the_limit() {
    let mut ui = root(UiInput {
        focus_id: Some("limited".into()),
        text: "cd".into(),
        ..Default::default()
    });
    let mut text = "ab".to_string();
    let _ = notwig_ui::widgets::text_edit_char_limit(&mut ui, "limited", &mut text, 3);
    assert_eq!(text, "abc");
}

#[test]
fn resize_handle_axis_selects_the_cursor() {
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(2.0, 2.0)),
        ..Default::default()
    });
    let _ = notwig_ui::widgets::resize_handle_axis(&mut ui, "resize", vec2(200.0, 6.0), true);
    assert_eq!(ui.cursor(), Some(notwig_ui::UiCursor::ResizeVertical));
}

#[test]
fn window_resizes_from_the_corner_handle() {
    let mut rect = Rect::from_min_size(Pos2::new(50.0, 60.0), vec2(300.0, 200.0));
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(340.0, 250.0)),
        pointer_down: true,
        active_id: Some("win.resize".into()),
        pointer_delta: vec2(40.0, 30.0),
        ..Default::default()
    });
    notwig_ui::widgets::window(&mut ui, "win", &mut rect, "Window", |_| {});
    assert_eq!(rect.width(), 340.0);
    assert_eq!(rect.height(), 230.0);
}

#[test]
fn pan_slider_drag_uses_the_full_travel() {
    let mut value = 0.0;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(295.0, 10.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::pan_slider(&mut ui, "pan", &mut value, 300.0);
    assert!(value > 0.99);
}

#[test]
fn fader_drag_uses_vertical_travel() {
    let mut value = -60.0;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(12.0, 2.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::fader(&mut ui, "fader", &mut value, -60.0, 6.0, 120.0);
    assert!(value > 5.9);
}

#[test]
fn centered_row_button_hit_rect_matches_painted_rect() {
    let mut ui = root(UiInput::default());
    let mut row = ui.row_centered(6.0, notwig_ui::ui_layout::Padding::ZERO);
    let response = row.button_with_id("target", "Target");
    let hit_rect = response.rect;
    ui.add(row);
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(
        hit_rect, painted,
        "centered-row button hit rect does not match the painted rect"
    );
}

#[test]
fn scrolled_button_hit_rect_matches_painted_rect() {
    let mut hit_rect = None;
    let mut ui = root(UiInput::default());
    let mut offset = vec2(0.0, 30.0);
    let _scroll_response =
        notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
            let response = content.button_with_id("target", "Target");
            hit_rect = Some(response.rect);
            for index in 0..8 {
                content.label(format!("Item {index}"));
            }
        });
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(
        hit_rect.expect("hit rect"),
        painted,
        "scrolled button hit rect does not match the painted rect"
    );
}

#[test]
fn paint_shapes_do_not_consume_layout_space() {
    let mut ui = root(UiInput::default());
    ui.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(20.0, 20.0)),
        notwig_ui::ui_layout::UiColor::rgb(20, 20, 20),
        0.0,
    );
    let response = ui.button_with_id("target", "Target");
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(response.rect, painted);
    assert_eq!(painted.top(), 0.0);
}

#[test]
fn scrolled_button_receives_click_at_painted_rect() {
    let mut offset = vec2(0.0, 30.0);
    let mut ui = root(UiInput::default());
    let mut first_hit = None;
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 40.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        first_hit = Some(content.button_with_id("target", "Target").rect);
    });
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(first_hit.expect("hit rect"), painted);
    assert!(
        painted.top() >= 0.0,
        "button should be visible: {painted:?}"
    );

    let mut offset = vec2(0.0, 30.0);
    let mut pressed = false;
    let mut ui = root(UiInput {
        pointer_pos: Some(painted.center()),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        pressed = content.button_with_id("target", "Target").pressed();
    });
    assert!(pressed, "scrolled button did not receive the click");
}

#[test]
fn nested_scroll_area_scrolls_and_hit_tests() {
    let mut offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(250.0, 40.0)),
        scroll_delta: vec2(0.0, -20.0),
        ..Default::default()
    });
    let mut row = ui.row(0.0, notwig_ui::ui_layout::Padding::ZERO);
    row.spacer(vec2(200.0, 0.0));
    let mut column = row.column(8.0, notwig_ui::ui_layout::Padding::same(16.0));
    let _response =
        notwig_ui::widgets::scroll_area(&mut column, "scroll", &mut offset, 80.0, |content| {
            content.spacer(vec2(0.0, 50.0));
            let _ = content.button_with_id("target", "Target");
            for index in 0..6 {
                content.label(format!("Item {index}"));
            }
        });
    row.add(column);
    ui.add(row);
    assert!(offset.y > 0.0);
    assert!(ui.input().scroll_metrics.contains_key("scroll"));
}

#[test]
fn scroll_wheel_moves_content_in_the_same_frame() {
    let mut offset = vec2(0.0, 0.0);
    let mut hit_rect = None;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(20.0, 20.0)),
        scroll_delta: vec2(0.0, -20.0),
        ..Default::default()
    });
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        hit_rect = Some(content.button_with_id("target", "Target").rect);
        for index in 0..6 {
            content.label(format!("Item {index}"));
        }
    });
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(hit_rect.expect("hit rect"), painted);
    assert_eq!(painted.top(), 34.0);
    assert_eq!(offset.y, 20.0);
}

#[test]
fn menu_button_closes_on_outside_click() {
    let mut open = true;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(350.0, 250.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let _ = notwig_ui::widgets::menu_button(&mut ui, "menu", "Menu", &mut open, |content| {
        content.label("Item");
    });
    assert!(!open);
}

#[test]
fn select_closes_on_outside_click() {
    let mut open = true;
    let mut value = 0;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(350.0, 250.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let _ = notwig_ui::widgets::select(&mut ui, "select", &mut value, &mut open, &["A", "B"]);
    assert!(!open);
}

#[test]
#[allow(clippy::items_after_statements)]
fn checkbox_paints_a_hover_background_and_cursor() {
    let mut checked = false;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(4.0, 8.0)),
        ..Default::default()
    });
    let _ = notwig_ui::widgets::checkbox(&mut ui, "hover", "Hover", &mut checked);
    assert_eq!(ui.take_cursor(), Some(notwig_ui::UiCursor::PointingHand));
    let scene = ui.scene(vec2(400.0, 300.0));
    fn has_hover_fill(node: &notwig_ui::ui_layout::PlacedNode) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ui::ui_layout::UiShape::Rect {
                    fill: Some(fill), ..
                },
        } = &node.kind
            && *fill == notwig_ui::ui_layout::UiColor::rgb(54, 54, 60)
        {
            return true;
        }
        node.children.iter().any(has_hover_fill)
    }
    assert!(has_hover_fill(&scene.root));
}

#[test]
#[allow(clippy::items_after_statements)]
fn scroll_area_draws_a_visible_track_and_thumb() {
    let mut offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        for index in 0..10 {
            content.label(format!("Item {index}"));
        }
    });
    let scene = ui.scene(vec2(400.0, 300.0));
    fn has_rect(
        node: &notwig_ui::ui_layout::PlacedNode,
        width: f32,
        fill: notwig_ui::ui_layout::UiColor,
    ) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::Shape {
            shape:
                notwig_ui::ui_layout::UiShape::Rect {
                    rect,
                    fill: Some(node_fill),
                    ..
                },
        } = &node.kind
            && (rect.width() - width).abs() < 0.01
            && *node_fill == fill
        {
            return true;
        }
        node.children
            .iter()
            .any(|child| has_rect(child, width, fill))
    }
    let theme = notwig_ui::Theme::default();
    assert!(has_rect(&scene.root, 8.0, theme.panel_light), "track");
    assert!(has_rect(&scene.root, 6.0, theme.grid_strong), "thumb");
}

#[test]
fn color_edit_closes_on_outside_click() {
    let mut open = true;
    let mut color = notwig_ui::ui_layout::UiColor::rgb(20, 30, 40);
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(350.0, 250.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let _ = notwig_ui::widgets::color_edit_button(&mut ui, "color", &mut color, &mut open);
    assert!(!open);
}

#[test]
#[allow(clippy::items_after_statements)]
fn text_edit_marks_hovered_state() {
    let mut text = "Text".to_string();
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(10.0, 10.0)),
        ..Default::default()
    });
    let _ = notwig_ui::widgets::text_edit(&mut ui, "hover.text", &mut text);
    assert_eq!(ui.take_cursor(), Some(notwig_ui::UiCursor::Text));
    let scene = ui.scene(vec2(400.0, 300.0));
    fn hovered(node: &notwig_ui::ui_layout::PlacedNode) -> bool {
        if let notwig_ui::ui_layout::PlacedKind::TextEdit { hovered, .. } = &node.kind {
            return *hovered;
        }
        node.children.iter().any(hovered)
    }
    assert!(hovered(&scene.root));
}

#[test]
fn scroll_offset_is_hard_clamped() {
    let mut offset = vec2(0.0, 100.0);
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        content.label("Only item");
    });
    assert_eq!(offset.y, 0.0);
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target");
    assert!(painted.is_none());
}

#[test]
fn known_scroll_metrics_clamp_before_layout() {
    let mut warmup_offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut warmup_offset, 80.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        let _ = content.button_with_id("target", "Target");
        for index in 0..6 {
            content.label(format!("Item {index}"));
        }
    });
    let metrics = ui.input().scroll_metrics.clone();
    let content_height = metrics["scroll"];
    let expected = content_height - 80.0;

    let mut offset = vec2(0.0, 190.0);
    let mut hit_rect = None;
    let mut ui = root(UiInput {
        scroll_metrics: metrics,
        ..Default::default()
    });
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        hit_rect = Some(content.button_with_id("target", "Target").rect);
        for index in 0..6 {
            content.label(format!("Item {index}"));
        }
    });
    let scene = ui.scene(vec2(400.0, 300.0));
    let painted = find_button_rect(&scene.root, "Target").expect("painted target");
    assert_eq!(offset.y, expected);
    assert_eq!(hit_rect.expect("hit rect"), painted);
}

#[test]
fn slider_drag_continues_across_frames() {
    let mut value = 0.5_f32;
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(60.0, 12.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::slider(&mut ui, "drag.slider", &mut value, 0.0, 1.0, 120.0);
    let after_press = value;

    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(100.0, 12.0)),
        pointer_down: true,
        pointer_delta: vec2(40.0, 0.0),
        active_id: Some("drag.slider".into()),
        ..Default::default()
    });
    notwig_ui::widgets::slider(&mut ui, "drag.slider", &mut value, 0.0, 1.0, 120.0);
    assert!(
        value > after_press,
        "slider did not continue dragging: {after_press} -> {value}"
    );
}

#[test]
fn scroll_end_positions_are_stable_across_frames() {
    let mut warmup_offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput::default());
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut warmup_offset, 80.0, |content| {
        content.spacer(vec2(0.0, 50.0));
        let _ = content.button_with_id("target", "Target");
        for index in 0..8 {
            content.label(format!("Item {index}"));
        }
    });
    let metrics = ui.input().scroll_metrics.clone();

    let mut offset = vec2(0.0, 0.0);
    let mut painted = Vec::new();
    for _ in 0..2 {
        let mut ui = root(UiInput {
            pointer_pos: Some(Pos2::new(20.0, 40.0)),
            scroll_delta: vec2(0.0, -1000.0),
            scroll_metrics: metrics.clone(),
            ..Default::default()
        });
        notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
            content.spacer(vec2(0.0, 50.0));
            let _ = content.button_with_id("target", "Target");
            for index in 0..8 {
                content.label(format!("Item {index}"));
            }
        });
        let scene = ui.scene(vec2(400.0, 300.0));
        painted.push(find_button_rect(&scene.root, "Target").expect("painted target"));
    }
    assert_eq!(painted[0], painted[1], "content jittered at the scroll end");
}

#[test]
fn text_edit_double_click_selects_a_word() {
    let mut text = "hello world".to_string();
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(60.0, 8.0)),
        pointer_pressed: true,
        pointer_double_clicked: true,
        ..Default::default()
    });
    notwig_ui::widgets::text_edit(&mut ui, "double.text", &mut text);
    let state = &ui.input().text_states["double.text"];
    assert_eq!(state.anchor, Some(6));
    assert_eq!(state.cursor, 11);
}

#[test]
fn text_edit_drag_selects_text() {
    let mut text = "abcdef".to_string();
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(5.0, 8.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::text_edit(&mut ui, "select.text", &mut text);
    let states = ui.input().text_states.clone();

    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(40.0, 8.0)),
        pointer_down: true,
        active_id: Some("select.text".into()),
        text_states: states,
        ..Default::default()
    });
    notwig_ui::widgets::text_edit(&mut ui, "select.text", &mut text);
    let state = &ui.input().text_states["select.text"];
    assert!(state.anchor.is_some());
    assert_ne!(state.anchor, Some(state.cursor));
}

#[test]
fn scroll_area_propagates_widget_actions_and_cursor() {
    let mut offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(10.0, 10.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        let _ = content.button_with_id("inner.button", "Inner");
    });
    assert!(
        ui.actions()
            .iter()
            .any(|action| action.id == "inner.button")
    );
}

#[test]
fn scroll_area_propagates_text_edit_state_and_cursor() {
    let mut offset = vec2(0.0, 0.0);
    let mut text = "abc".to_string();
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(10.0, 10.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    notwig_ui::widgets::scroll_area(&mut ui, "scroll", &mut offset, 80.0, |content| {
        let _ = notwig_ui::widgets::text_edit(content, "inner.text", &mut text);
    });
    assert!(ui.input().text_states.contains_key("inner.text"));
    assert_eq!(ui.take_cursor(), Some(notwig_ui::UiCursor::Text));
    assert!(ui.take_focus_request().is_some());
}

#[test]
fn nested_scrolled_text_edit_focuses_and_types() {
    let mut text = "abc".to_string();
    let mut offset = vec2(0.0, 0.0);
    let mut ui = root(UiInput {
        pointer_pos: Some(Pos2::new(60.0, 16.0)),
        pointer_pressed: true,
        ..Default::default()
    });
    let mut row = ui.row(0.0, notwig_ui::ui_layout::Padding::ZERO);
    row.spacer(vec2(40.0, 0.0));
    let mut column = row.column(8.0, notwig_ui::ui_layout::Padding::same(8.0));
    let mut hit = None;
    notwig_ui::widgets::scroll_area(&mut column, "scroll", &mut offset, 80.0, |content| {
        let response = notwig_ui::widgets::text_edit(content, "inner.text", &mut text);
        hit = Some(response.rect);
    });
    row.add(column);
    ui.add(row);
    assert!(hit.is_some(), "text edit not built");
    let focus = ui.take_focus_request().expect("focus request");
    assert_eq!(focus, "inner.text");
    let states = ui.input().text_states.clone();
    assert_eq!(ui.take_cursor(), Some(notwig_ui::UiCursor::Text));

    let mut ui = root(UiInput {
        focus_id: Some(focus),
        text_states: states,
        text: "x".into(),
        key_space: false,
        ..Default::default()
    });
    let mut row = ui.row(0.0, notwig_ui::ui_layout::Padding::ZERO);
    row.spacer(vec2(40.0, 0.0));
    let mut column = row.column(8.0, notwig_ui::ui_layout::Padding::same(8.0));
    notwig_ui::widgets::scroll_area(&mut column, "scroll", &mut offset, 80.0, |content| {
        let _ = notwig_ui::widgets::text_edit(content, "inner.text", &mut text);
    });
    row.add(column);
    ui.add(row);
    assert_eq!(text, "axbc");
}

#[test]
fn long_singleline_text_does_not_grow_the_field() {
    let mut short = "a".to_string();
    let mut ui = root(UiInput::default());
    let short_width =
        notwig_ui::widgets::text_edit_sized(&mut ui, "short", &mut short, 180.0, false)
            .rect
            .width();

    let mut long = "a very long line of text that should scroll".to_string();
    let mut ui = root(UiInput::default());
    let long_width = notwig_ui::widgets::text_edit_sized(&mut ui, "long", &mut long, 180.0, false)
        .rect
        .width();
    assert_eq!(short_width, long_width);
    assert_eq!(long_width, 188.0);
}
