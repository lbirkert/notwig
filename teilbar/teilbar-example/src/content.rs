use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionError, Task};

use crate::contract::{Content, Page};
use crate::style::DemoStyle;

/// Main content extension.
pub struct ContentView {
    page: Arc<Mutex<Page>>,
}

impl ContentView {
    pub fn new(page: Arc<Mutex<Page>>) -> Self {
        Self { page }
    }
}

impl Content for ContentView {
    fn draw(
        &self,
        ui: teilbar_ext::UiBuilder,
    ) -> Task<Result<teilbar_ext::UiBuilder, ExtensionError>> {
        let page = *self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let style = DemoStyle::default();
        let content_style = style
            .content
            .with_min_size(egui::vec2(ui.max_rect().width(), 360.0));
        let mut column = ui.styled_column(content_style);
        match page {
            Page::Home => {
                column.label_with_style("Everything is an Extension", style.heading.clone());
                column.label_with_style(
                    "The shell, header, sidebar, content, and status line are all implementations of the example's own points.",
                    style.muted.clone(),
                );
                column.separator();
                for line in [
                    "demo.app composes the regions",
                    "demo.header draws the top bar",
                    "demo.sidebar switches pages",
                    "demo.content renders this view",
                    "demo.status contributes footer entries",
                ] {
                    column.label_with_style(format!("• {line}"), style.body.clone());
                }
            }
            Page::Extensions => {
                column.label_with_style("Extension points", style.heading.clone());
                column.label_with_style(
                    "These points belong to the example, not to Teilbar.",
                    style.muted.clone(),
                );
                column.separator();
                for point in [
                    "demo.app",
                    "demo.header",
                    "demo.sidebar",
                    "demo.content",
                    "demo.status",
                ] {
                    column.label_with_style(point, style.body.clone());
                }
            }
        }
        Task::ready(Ok(column))
    }
}
