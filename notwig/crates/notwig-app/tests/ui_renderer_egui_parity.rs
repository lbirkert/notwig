use egui::Context;
use egui::emath::{Rect, vec2};
use notwig_ext_core::ui_layout::{Layout, LayoutUi, Spacing};

fn ui(ctx: &Context, layout: egui::Layout) -> egui::Ui {
    let _ = ctx.run(egui::RawInput::default(), |_| {});
    egui::Ui::new(
        ctx.clone(),
        egui::Id::new("parity"),
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(
                egui::emath::Pos2::ZERO,
                vec2(200.0, 200.0),
            ))
            .layout(layout),
    )
}

#[test]
fn vertical_layout_matches_egui() {
    let ctx = Context::default();
    let mut ui = ui(&ctx, egui::Layout::top_down(egui::Align::LEFT));
    let mut layout = LayoutUi::new(
        Rect::from_min_size(egui::emath::Pos2::ZERO, vec2(200.0, 200.0)),
        Layout::top_down(egui::emath::Align::LEFT),
        Spacing::default(),
    );
    for _ in 0..3 {
        let egui_rect = ui.allocate_space(vec2(40.0, 20.0)).1;
        let rect = layout.allocate_space(vec2(40.0, 20.0));
        assert_eq!(rect, egui_rect);
    }
}

#[test]
fn horizontal_layout_matches_egui() {
    let ctx = Context::default();
    let mut ui = ui(&ctx, egui::Layout::left_to_right(egui::Align::TOP));
    let mut layout = LayoutUi::new(
        Rect::from_min_size(egui::emath::Pos2::ZERO, vec2(200.0, 200.0)),
        Layout::left_to_right(egui::emath::Align::TOP),
        Spacing::default(),
    );
    for _ in 0..3 {
        let egui_rect = ui.allocate_space(vec2(40.0, 20.0)).1;
        let rect = layout.allocate_space(vec2(40.0, 20.0));
        assert_eq!(rect, egui_rect);
    }
}
