use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::ui_layout::{Padding, PlacedKind, PlacedNode};
use notwig_ui::widgets;
use teilbar_ui::{Theme, UiBuilder, UiInput};

fn root() -> UiBuilder {
    notwig_ui::configure_defaults();
    UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)),
        UiInput::default(),
    )
}

fn find_label(node: &PlacedNode, text: &str) -> Option<Rect> {
    if let PlacedKind::Label {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_label(child, text))
}

#[test]
fn painted_backgrounds_do_not_move_following_content() {
    let mut ui = root();
    ui.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0)),
        Theme::default().panel,
        0.0,
    );
    ui.set_min_size(vec2(400.0, 300.0));
    let mut column = ui.column(0.0, Padding::same(10.0));
    column.label("Hello");
    ui.add(column);

    let scene = ui.scene(vec2(400.0, 300.0));
    let label = find_label(&scene.root, "Hello").expect("label");
    assert!(label.left() < 30.0, "label was {label:?}");
    assert!(label.top() < 30.0, "label was {label:?}");
}

#[test]
fn min_size_reserves_space_without_moving_content() {
    let mut ui = root();
    let mut column = ui.column(0.0, Padding::same(10.0));
    column.label("Hello");
    column.set_min_size(vec2(400.0, 300.0));
    ui.add(column);

    let scene = ui.scene(vec2(400.0, 300.0));
    let label = find_label(&scene.root, "Hello").expect("label");
    assert!(label.top() < 30.0, "label was {label:?}");
    assert_eq!(scene.size, vec2(400.0, 300.0));
}

#[test]
fn popout_window_content_starts_inside_the_window() {
    let mut ui = root();
    let mut window_rect = Rect::from_min_size(Pos2::new(20.0, 30.0), vec2(300.0, 200.0));
    widgets::window(
        &mut ui,
        "test.window",
        &mut window_rect,
        "Window Title",
        |content| {
            content.label("Body");
        },
    );

    let scene = ui.scene(vec2(400.0, 300.0));
    let title = find_label(&scene.root, "Window Title").expect("title");
    let body = find_label(&scene.root, "Body").expect("body");
    assert!(title.top() >= window_rect.top());
    assert!(title.bottom() <= window_rect.top() + 40.0);
    assert!(body.top() >= title.bottom());
    assert!(body.top() < window_rect.center().y);
}

#[test]
fn click_requires_the_press_to_belong_to_the_same_widget() {
    let pointer = Pos2::new(5.0, 5.0);
    let mut ui = root();
    ui.input_mut().pointer_pos = Some(pointer);
    ui.input_mut().active_id = Some("same".into());
    ui.input_mut().pointer_released = true;
    let response = ui.button_with_id("same", "Same");
    assert!(response.clicked());

    let mut other = root();
    other.input_mut().pointer_pos = Some(pointer);
    other.input_mut().active_id = Some("different".into());
    other.input_mut().pointer_released = true;
    let response = other.button_with_id("same", "Same");
    assert!(!response.clicked());
}

#[test]
fn painted_backgrounds_are_ordered_before_content() {
    let mut ui = root();
    let background = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
    ui.paint_rect_filled(background, Theme::default().panel, 0.0);
    ui.label("Hello");

    let scene = ui.scene(vec2(400.0, 300.0));
    let first = scene.root.children.first().expect("background node");
    let label = find_label(&scene.root, "Hello").expect("label");
    assert_eq!(first.rect, background);
    assert!(matches!(first.kind, PlacedKind::Container));
    assert!(label.top() >= background.top());
}

#[test]
fn overlay_propagates_actions_from_popup_content() {
    let mut ui = root();
    ui.input_mut().pointer_pos = Some(Pos2::new(12.0, 40.0));
    ui.input_mut().pointer_pressed = true;
    let mut window_rect = Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0));
    widgets::window(
        &mut ui,
        "test.window",
        &mut window_rect,
        "Title",
        |content| {
            content.button_with_id("popup.button", "Inner");
        },
    );
    assert!(
        ui.actions()
            .iter()
            .any(|action| action.id == "popup.button")
    );
}

#[test]
#[allow(clippy::items_after_statements)]
fn response_rect_matches_the_placed_button_rect() {
    let mut ui = root();
    let response = ui.button_with_id("check.button", "Check");
    let scene = ui.scene(vec2(400.0, 300.0));
    fn find_button(node: &PlacedNode, id: &str) -> Option<Rect> {
        if let PlacedKind::Button { id: node_id, .. } = &node.kind
            && node_id == id
        {
            return Some(node.rect);
        }
        node.children
            .iter()
            .find_map(|child| find_button(child, id))
    }
    assert_eq!(
        find_button(&scene.root, "check.button"),
        Some(response.rect)
    );
}

#[test]
fn button_reports_hover_at_its_rect() {
    let mut ui = root();
    ui.input_mut().pointer_pos = Some(Pos2::new(5.0, 5.0));
    assert!(ui.button_with_id("hover.button", "Hover").hovered());

    let mut elsewhere = root();
    elsewhere.input_mut().pointer_pos = Some(Pos2::new(390.0, 290.0));
    assert!(!elsewhere.button_with_id("hover.button", "Hover").hovered());
}

#[test]
fn centered_labels_land_in_the_middle_of_their_box() {
    let mut ui = root();
    ui.label_centered(
        "X",
        notwig_ui::ui_layout::UiTextStyle::default(),
        vec2(40.0, 40.0),
    );
    let scene = ui.scene(vec2(400.0, 300.0));
    let label = find_label(&scene.root, "X").expect("centered label");
    assert!((label.center().x - 20.0).abs() < 1.0, "label was {label:?}");
    assert!((label.center().y - 20.0).abs() < 1.0, "label was {label:?}");
}

#[test]
#[allow(clippy::items_after_statements)]
fn button_nodes_carry_hover_state_for_the_renderer() {
    let mut ui = root();
    ui.input_mut().pointer_pos = Some(Pos2::new(5.0, 5.0));
    ui.button_with_id("hover.state", "Hover");
    let scene = ui.scene(vec2(400.0, 300.0));
    fn find_button(node: &PlacedNode, id: &str) -> Option<bool> {
        if let PlacedKind::Button {
            id: node_id,
            hovered,
            ..
        } = &node.kind
            && node_id == id
        {
            return Some(*hovered);
        }
        node.children
            .iter()
            .find_map(|child| find_button(child, id))
    }
    assert_eq!(find_button(&scene.root, "hover.state"), Some(true));
}
