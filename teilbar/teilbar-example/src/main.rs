#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

mod app;
mod content;
mod contract;
mod header;
mod sidebar;
mod status;
mod style;

use std::sync::{Arc, Mutex};

use app::DemoApp;
use content::ContentView;
use contract::{AppPoint, ContentPoint, HeaderPoint, PACK, Page, SidebarPoint, StatusPoint};
use eframe::egui;
use header::HeaderView;
use sidebar::SidebarView;
use status::{CountStatus, VersionStatus};
use teilbar::{Runtime, RuntimeConfig};
use teilbar_ext::{Cx, ExtensionPack, UiBuilder, UiInput};
use teilbar_ui::UiHost;

struct ExampleWindow {
    ui_host: UiHost,
    cx: Cx,
    runtime: Runtime,
}

impl eframe::App for ExampleWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let _frame = self.ui_host.show(ctx, rect, |builder| {
                    let root = self.cx.extension(AppPoint);
                    self.runtime
                        .block_on(root.draw(builder))
                        .unwrap_or_else(|error| {
                            let mut fallback = UiBuilder::new(rect, UiInput::default());
                            fallback.label(format!("draw error: {error}"));
                            fallback
                        })
                });
            });
    }
}

fn build(pack: &mut ExtensionPack) {
    let page = Arc::new(Mutex::new(Page::Home));

    pack.defines(AppPoint);
    pack.defines(HeaderPoint);
    pack.defines(SidebarPoint);
    pack.defines(ContentPoint);
    pack.defines(StatusPoint);

    pack.adds(HeaderPoint, || HeaderView);
    let sidebar_page = Arc::clone(&page);
    let content_page = Arc::clone(&page);
    pack.adds(SidebarPoint, move || SidebarView::new(sidebar_page));
    pack.adds(ContentPoint, move || ContentView::new(content_page));
    pack.adds(StatusPoint, || VersionStatus);
    pack.adds(StatusPoint, || CountStatus::new("5 regions · 6 points"));
    pack.adds(StatusPoint, || {
        CountStatus::new("direct in-process dispatch")
    });
    pack.adds(AppPoint, || DemoApp);
}

fn build_runtime() -> (Runtime, Cx) {
    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, build)
        .build()
        .expect("example pack");
    let cx = runtime.context();
    (runtime, cx)
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt::init();
    let (runtime, cx) = build_runtime();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([900.0, 600.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Teilbar Example",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ExampleWindow {
                ui_host: UiHost::new(cc.egui_ctx.clone()),
                cx,
                runtime,
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_the_application() {
        let (runtime, cx) = build_runtime();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
        let context = egui::Context::default();
        let mut host = UiHost::new(context.clone());
        let mut frame = None;
        let _ = context.run(egui::RawInput::default(), |context| {
            frame = Some(host.show(context, rect, |builder| {
                let root = cx.extension(AppPoint);
                runtime
                    .block_on(root.draw(builder))
                    .unwrap_or_else(|error| {
                        let mut fallback = UiBuilder::new(rect, UiInput::default());
                        fallback.label(format!("draw error: {error}"));
                        fallback
                    })
            }));
        });
        let frame = frame.expect("one UI frame");
        assert!(frame.scene.size.x > 0.0);
        assert!(frame.scene.size.y > 0.0);
        assert!(frame.scene.size.x <= rect.width() + 0.5);
        assert!(frame.scene.size.y <= rect.height() + 0.5);
    }
}
