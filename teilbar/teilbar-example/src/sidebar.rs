use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionError, Task};
use teilbar_ui::Padding;

use crate::contract::{Page, Sidebar};

/// Left navigation extension.
pub struct SidebarView {
    page: Arc<Mutex<Page>>,
}

impl SidebarView {
    pub fn new(page: Arc<Mutex<Page>>) -> Self {
        Self { page }
    }
}

impl Sidebar for SidebarView {
    fn draw(
        &self,
        ui: teilbar_ext::UiBuilder,
    ) -> Task<Result<teilbar_ext::UiBuilder, ExtensionError>> {
        let mut column = ui.column(4.0, Padding::same(8.0));
        column.set_min_size(egui::vec2(180.0, 0.0));

        let selected = *self
            .page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if column
            .button_selectable_with_id("nav.home", "Home", selected == Page::Home)
            .clicked()
        {
            *self
                .page
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Page::Home;
        }
        if column
            .button_selectable_with_id("nav.extensions", "Extensions", selected == Page::Extensions)
            .clicked()
        {
            *self
                .page
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Page::Extensions;
        }
        Task::ready(Ok(column))
    }
}
