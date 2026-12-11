//! Side-by-side egui and `UiBuilder` showcase.
//!
//! Run with:
//!
//! ```sh
//! cargo run -p notwig-app --example ui_builder_showcase
//! ```

use eframe::egui;
use notwig_app::ui_showcase::Showcase;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("UiBuilder / egui showcase")
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "UiBuilder / egui showcase",
        options,
        Box::new(|cc| {
            notwig_ext_core::configure(&cc.egui_ctx);
            Ok(Box::new(App {
                showcase: Showcase::new(cc.egui_ctx.clone()),
            }))
        }),
    )
}

struct App {
    showcase: Showcase,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.showcase.update(ctx);
    }
}
