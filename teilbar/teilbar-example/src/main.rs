mod app;
mod content;
mod contract;
mod header;
mod sidebar;
mod status;
mod style;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use app::DemoApp;
use content::ContentView;
use contract::{
    App, Content, EP_APP, EP_CONTENT, EP_HEADER, EP_SIDEBAR, EP_STATUS, Header, Page, Sidebar,
    Status,
};
use eframe::egui;
use header::HeaderView;
use sidebar::SidebarView;
use status::{CountStatus, VersionStatus};
use teilbar_ext::{CoreExtensionRegistry, UiBuilder, UiInput, block_on};
use teilbar_ui::UiHost;

struct ExampleWindow {
    ui_host: UiHost,
    app: Arc<DemoApp>,
}

impl eframe::App for ExampleWindow {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let _frame = self.ui_host.show(ctx, rect, |builder| {
                    block_on(self.app.draw(builder)).unwrap_or_else(|error| {
                        let mut fallback = UiBuilder::new(rect, UiInput::default());
                        fallback.label(format!("draw error: {error}"));
                        fallback
                    })
                });
            });
    }
}

fn build_app() -> Arc<DemoApp> {
    let registry = Rc::new(RefCell::new(CoreExtensionRegistry::new()));
    let page = Arc::new(Mutex::new(Page::Home));

    let (header, sidebar, content, statuses) = {
        let mut registry = registry.borrow_mut();

        let header: Arc<dyn Header> = Arc::new(HeaderView);
        registry.register(EP_HEADER, "demo.header", header).unwrap();

        let sidebar: Arc<dyn Sidebar> = Arc::new(SidebarView::new(Arc::clone(&page)));
        registry
            .register(EP_SIDEBAR, "demo.sidebar", sidebar)
            .unwrap();

        let content: Arc<dyn Content> = Arc::new(ContentView::new(Arc::clone(&page)));
        registry
            .register(EP_CONTENT, "demo.content", content)
            .unwrap();

        let version: Arc<dyn Status> = Arc::new(VersionStatus);
        registry
            .register(EP_STATUS, "demo.status.version", version)
            .unwrap();

        let count: Arc<dyn Status> = Arc::new(CountStatus);
        registry
            .register(EP_STATUS, "demo.status.count", count)
            .unwrap();

        (
            registry.get_extension(EP_HEADER),
            registry.get_extension(EP_SIDEBAR),
            registry.get_extension(EP_CONTENT),
            registry.get_extensions(EP_STATUS),
        )
    };

    let app = Arc::new(DemoApp::new(header, sidebar, content, statuses));
    {
        let mut registry = registry.borrow_mut();
        let root: Arc<dyn App> = app.clone();
        registry.register(EP_APP, "demo.app", root).unwrap();
    }
    app
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt::init();
    let app = build_app();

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
                app,
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_the_application() {
        let app = build_app();
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
        let context = egui::Context::default();
        let mut host = UiHost::new(context.clone());
        let mut frame = None;
        let _ = context.run(egui::RawInput::default(), |context| {
            frame = Some(host.show(context, rect, |builder| {
                block_on(app.draw(builder)).unwrap_or_else(|error| {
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
