use egui::{Rect, vec2};
use notwig_app::ui_builder_host::UiBuilderHost;
use notwig_ext_api::UiBuilder;

#[test]
fn paints_a_caller_built_ui_tree() {
    let context = egui::Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    let host = UiBuilderHost::new(context);
    egui::__run_test_ui(|ui| {
        let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(240.0, 120.0));
        let used = host.show(ui.painter(), rect, |mut builder: UiBuilder| {
            builder.label("Project");
            let mut column = builder.column(4.0, notwig_ext_core::ui_layout::Padding::same(4.0));
            column.button("play", "Play");
            builder.add(column);
            builder
        });
        assert!(used.width() > 0.0);
    });
}
