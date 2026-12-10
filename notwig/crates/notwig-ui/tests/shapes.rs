use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::ui_layout::{UiColor, UiKind, UiShape};
use teilbar_ui::{UiBuilder, UiInput};

#[test]
fn shapes_allocate_and_place() {
    notwig_ui::configure_defaults();
    let mut ui = UiBuilder::new(
        Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0)),
        UiInput::default(),
    );
    let rect = ui.rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(40.0, 20.0)),
        UiColor::rgb(10, 20, 30),
        3.0,
    );
    assert_eq!(rect.size(), vec2(40.0, 20.0));
    ui.line(
        vec![Pos2::ZERO, Pos2::new(40.0, 20.0)],
        UiColor::WHITE,
        1.0,
        vec2(40.0, 20.0),
    );
    let node = ui.finish();
    let UiKind::Column { children, .. } = &node.kind else {
        panic!("expected a column");
    };
    assert!(
        children
            .iter()
            .any(|child| matches!(child.kind, UiKind::Shape { .. }))
    );
    let UiKind::Shape {
        shape: UiShape::Rect { .. },
    } = &children[0].kind
    else {
        panic!("expected a rect shape");
    };
}
