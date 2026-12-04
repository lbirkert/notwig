use egui::{Context, Rect};

use teilbar_ui::UiHost;

#[test]
fn paints_a_simple_builder() {
    let context = Context::default();
    let mut host = UiHost::new(context.clone());
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    let mut frame = None;
    let _ = context.run(egui::RawInput::default(), |context| {
        frame = Some(host.show(context, rect, |mut builder| {
            builder.label("Hello, Teilbar");
            builder
        }));
    });
    let frame = frame.expect("one frame");
    assert!(frame.scene.size.x > 0.0);
}
