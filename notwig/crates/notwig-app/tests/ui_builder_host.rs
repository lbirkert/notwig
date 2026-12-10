use egui::{Pos2, Rect, vec2};
use teilbar_ui::{Renderer, UiBuilder, UiInput};

#[test]
fn paints_a_caller_built_ui_tree() {
    let context = egui::Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    let renderer = Renderer::new(context);
    egui::__run_test_ui(|ui| {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(240.0, 120.0));
        let mut builder = UiBuilder::new(rect, UiInput::default());
        builder.label("Project");
        let mut column = builder.column(4.0, teilbar_ui::ui_layout::Padding::same(4.0));
        column.button("Play");
        builder.add(column);
        let scene = renderer.layout(&builder.finish(), rect.size());
        renderer.paint(&scene, ui.painter());
        assert!(scene.size.x > 0.0);
        assert!(Rect::from_min_size(rect.min, scene.size).width() > 0.0);
    });
}
