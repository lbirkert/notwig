use egui::Rect;
use notwig_app::ui_renderer::Renderer;
use notwig_contracts::{UiBuilder, UiInput, UiShape};
use notwig_ext_core::ui_layout::UiColor;

#[test]
fn renderer_paints_shapes() {
    let context = egui::Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    let renderer = Renderer::new(context.clone());
    renderer.register_texture(
        "dot",
        egui::ColorImage::filled([1, 1], egui::Color32::WHITE),
    );
    let mut builder = UiBuilder::new(
        Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 80.0)),
        UiInput::default(),
    );
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(80.0, 40.0));
    builder.rect_filled(rect, UiColor::rgb(40, 80, 120), 4.0);
    builder.rect_stroke(rect, UiColor::WHITE, 1.0, 4.0);
    builder.line(
        vec![egui::Pos2::ZERO, egui::pos2(80.0, 40.0)],
        UiColor::WHITE,
        1.0,
        egui::vec2(80.0, 40.0),
    );
    builder.circle(
        egui::pos2(20.0, 20.0),
        10.0,
        Some(UiColor::WHITE),
        None,
        egui::vec2(40.0, 40.0),
    );
    builder.image(
        Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(8.0, 8.0)),
        "dot",
        UiColor::WHITE,
    );
    builder.shape(
        UiShape::Polygon {
            points: vec![
                egui::pos2(0.0, 0.0),
                egui::pos2(30.0, 0.0),
                egui::pos2(15.0, 20.0),
            ],
            fill: Some(UiColor::WHITE),
            stroke: None,
        },
        egui::vec2(30.0, 20.0),
    );
    let actionless = builder.take_actions();
    assert_eq!(actionless, Vec::new());
    let scene = renderer.layout(&builder.finish(), egui::vec2(120.0, 80.0));
    egui::__run_test_ui(|ui| {
        renderer.paint(&scene, ui.painter());
    });
}
