use egui::Rect;
use notwig_app::ui_host::UiHost;
use notwig_ext_api::{AppExtension, ExtensionError, Task, UiBuilder};

struct TestApp;

impl AppExtension for TestApp {
    fn draw(&self, mut ui: UiBuilder) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.label("Root");
        Task::ready(Ok(ui))
    }
}

#[test]
fn paints_the_root_extension() {
    let context = egui::Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    let host = UiHost::new(context.clone());
    let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(240.0, 120.0));
    let actions = host.draw(&context, rect, &TestApp, |_, _| {});
    assert_eq!(actions, Vec::new());
}
