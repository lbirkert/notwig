use egui::{Pos2, Rect};
use teilbar_ui::ui_layout::{UiKind, UiShape};
use teilbar_ui::{
    Padding, SurfaceStyle, UiBuilder, UiColor, UiInput, default_assets, update_assets,
};

fn has_filled_rect(node: &teilbar_ui::ui_layout::UiNode) -> bool {
    match &node.kind {
        UiKind::Shape {
            shape: UiShape::Rect { fill, .. },
        } => fill.is_some(),
        UiKind::Column { children, .. }
        | UiKind::Row { children, .. }
        | UiKind::Stack { children, .. }
        | UiKind::Grid { children, .. }
        | UiKind::Columns { children, .. } => children.iter().any(has_filled_rect),
        UiKind::Scroll { child, .. } | UiKind::Overlay { child, .. } => has_filled_rect(child),
        _ => false,
    }
}

#[test]
fn styled_container_paints_a_surface() {
    update_assets(default_assets(1.0));
    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0));
    let mut ui = UiBuilder::new(rect, UiInput::default());
    let mut card = ui.styled_column(
        SurfaceStyle::filled(UiColor::rgb(30, 32, 38))
            .with_stroke(UiColor::rgb(60, 64, 74), 1.0)
            .with_corner(8.0)
            .with_padding(Padding::same(12.0)),
    );
    card.label("styled");
    ui.add(card);
    let node = ui.finish();
    assert!(
        has_filled_rect(&node),
        "styled container should emit a filled rect surface"
    );
}
