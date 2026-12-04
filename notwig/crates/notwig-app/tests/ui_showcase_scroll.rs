use eframe::egui;
use notwig_app::ui_renderer::Renderer;
use notwig_app::ui_showcase::{BuilderState, show_builder};

#[test]
fn builder_showcase_page_scrolls_with_the_wheel() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(egui::RawInput::default(), |_| {});
    let renderer = Renderer::new(ctx.clone());
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let mut state = BuilderState::default();
    let pointer = egui::pos2(600.0, 300.0);
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(rect),
            events: vec![
                egui::Event::PointerMoved(pointer),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -120.0),
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            let layer_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("showcase.scroll"),
            ));
            show_builder(ctx, &layer_painter, rect, 400.0, &renderer, &mut state);
        },
    );
    assert!(
        state.scroll_offset().y > 0.0,
        "builder page did not scroll: {:?}",
        state.scroll_offset()
    );
}
