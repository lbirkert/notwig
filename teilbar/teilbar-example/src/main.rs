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
use contract::{AppPoint, ContentPoint, HeaderPoint, Page, SidebarPoint, StatusPoint};
use eframe::egui;
use header::HeaderView;
use sidebar::SidebarView;
use status::{CountStatus, VersionStatus};
use teilbar_ext::{Cx, Extension, LocalRuntimeCalls, UiBuilder, UiInput, block_on};
use teilbar_ui::UiHost;

struct ExampleWindow {
    ui_host: UiHost,
    cx: Cx,
    _extension: Arc<Extension>,
}

impl eframe::App for ExampleWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let _frame = self.ui_host.show(ctx, rect, |builder| {
                    let root = self.cx.extension(AppPoint);
                    block_on(root.draw(builder)).unwrap_or_else(|error| {
                        let mut fallback = UiBuilder::new(rect, UiInput::default());
                        fallback.label(format!("draw error: {error}"));
                        fallback
                    })
                });
            });
    }
}

fn build_runtime() -> (Arc<Extension>, Cx) {
    let page = Arc::new(Mutex::new(Page::Home));
    let mut extension = Extension::new();

    extension
        .register_extension(HeaderPoint, HeaderView)
        .expect("header contract");
    extension
        .register_extension(SidebarPoint, SidebarView::new(Arc::clone(&page)))
        .expect("sidebar contract");
    extension
        .register_extension(ContentPoint, ContentView::new(page))
        .expect("content contract");
    extension
        .register_extension(StatusPoint, VersionStatus)
        .expect("version status contract");
    extension
        .register_extension(StatusPoint, CountStatus::new("5 regions · 6 points"))
        .expect("count status contract");
    extension
        .register_extension(StatusPoint, CountStatus::new("direct in-process dispatch"))
        .expect("count status contract");
    extension
        .register_extension(AppPoint, DemoApp)
        .expect("app contract");

    let extension = extension.into_shared();
    let cx = extension.root_cx(Arc::new(LocalRuntimeCalls), 1);
    (extension, cx)
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt::init();
    let (extension, cx) = build_runtime();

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
                _extension: extension,
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_the_application() {
        let (_extension, cx) = build_runtime();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
        let context = egui::Context::default();
        let mut host = UiHost::new(context.clone());
        let mut frame = None;
        let _ = context.run(egui::RawInput::default(), |context| {
            frame = Some(host.show(context, rect, |builder| {
                let root = cx.extension(AppPoint);
                block_on(root.draw(builder)).unwrap_or_else(|error| {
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
