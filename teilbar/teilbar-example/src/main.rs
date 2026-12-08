#![allow(clippy::unused_async, clippy::unused_async_trait_impl)]

#[path = "ext-core/mod.rs"]
mod ext_core;

use std::time::Instant;

use eframe::egui;
use ext_core::{
    AppEp, ContentEp, ContentView, CountStatus, DemoApp, HeaderEp, HeaderView, NavigationEp,
    NavigationService, PACK, SidebarEp, SidebarView, StatusEp, VersionStatus,
};
use teilbar::{Runtime, RuntimeConfig};
use teilbar_ext::{Cx, ExtensionPack, UiBuilder, UiInput};
use teilbar_ui::UiHost;

struct ExampleWindow {
    ui_host: UiHost,
    cx: Cx,
    runtime: Runtime,
    last_frame: Instant,
    last_log: Instant,
    fps: f64,
}

impl eframe::App for ExampleWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let delta = now.duration_since(self.last_frame).as_secs_f64();
        self.last_frame = now;
        if delta > 0.0 {
            let instant = 1.0 / delta;
            self.fps = if self.fps == 0.0 {
                instant
            } else {
                self.fps * 0.9 + instant * 0.1
            };
        }
        ctx.request_repaint();
        let fps = self.fps;
        if self.last_log.elapsed().as_secs() >= 2 {
            self.last_log = Instant::now();
            eprintln!("TEILBAR_EXAMPLE: frame, fps={fps:.1}");
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let _frame = self.ui_host.show(ctx, rect, |builder| {
                    let root = self.cx.extension(AppEp);
                    self.runtime
                        .block_on(root.draw(builder))
                        .unwrap_or_else(|error| {
                            let mut fallback = UiBuilder::new(rect, UiInput::default());
                            fallback.label(format!("draw error: {error}"));
                            fallback
                        })
                });
                egui::Window::new("FPS")
                    .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, 8.0))
                    .collapsible(false)
                    .resizable(false)
                    .title_bar(false)
                    .show(ctx, |ui| {
                        ui.label(format!("{fps:.0} FPS"));
                    });
            });
    }
}

fn build(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
    pack.defines(HeaderEp);
    pack.defines(SidebarEp);
    pack.defines(ContentEp);
    pack.defines(NavigationEp);
    pack.defines(StatusEp);

    pack.adds(HeaderEp, || HeaderView);
    pack.adds(NavigationEp, NavigationService::new);
    pack.adds(SidebarEp, || SidebarView);
    pack.adds(ContentEp, || ContentView);
    pack.adds(StatusEp, || VersionStatus);
    pack.adds(StatusEp, || CountStatus::new("5 regions · 6 points"));
    pack.adds(StatusEp, || CountStatus::new("direct in-process dispatch"));
    pack.adds(AppEp, || DemoApp);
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
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    eprintln!("TEILBAR_EXAMPLE: started");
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
                last_frame: Instant::now(),
                last_log: Instant::now(),
                fps: 0.0,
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
                let root = cx.extension(AppEp);
                runtime.block_on(root.draw(builder)).expect("root draw")
            }));
        });
        let frame = frame.expect("one UI frame");
        assert!(frame.scene.size.x > 0.0);
        assert!(frame.scene.size.y > 0.0);
        assert!(frame.scene.size.x <= rect.width() + 0.5);
        assert!(frame.scene.size.y <= rect.height() + 0.5);
    }
}

#[test]
fn navigation_switches_page() {
    use crate::ext_core::Page;
    let (runtime, cx) = build_runtime();
    runtime
        .block_on(cx.extension(NavigationEp).select(Page::Extensions))
        .expect("select");
    let page = runtime
        .block_on(cx.extension(NavigationEp).page())
        .expect("page");
    assert_eq!(page, Page::Extensions);
}
