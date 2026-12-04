use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionError, Task};

use crate::contract::{Page, Sidebar};
use crate::style::DemoStyle;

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
        let style = DemoStyle::default();
        let sidebar_style = style.sidebar.with_min_size(egui::vec2(220.0, 360.0));
        let mut column = ui.styled_column(sidebar_style);
        column.label_with_style("NAVIGATION", style.nav.clone());
        column.spacer(egui::vec2(0.0, 2.0));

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
