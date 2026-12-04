use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionError, Task};
use teilbar_ui::Padding;

use crate::contract::{Content, Page};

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
        let mut column = ui.column(8.0, Padding::same(16.0));
        match page {
            Page::Home => {
                column.label("The shell is an extension.");
                column.label("The header is an extension.");
                column.label("The sidebar is an extension.");
                column.label("This content is an extension.");
                column.label("The status line is an extension.");
            }
            Page::Extensions => {
                column.label("Registered extension points:");
                column.label("demo.app");
                column.label("demo.header");
                column.label("demo.sidebar");
                column.label("demo.content");
                column.label("demo.status");
            }
        }
        Task::ready(Ok(column))
    }
}
