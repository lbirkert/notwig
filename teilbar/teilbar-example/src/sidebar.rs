use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionError, UiBuilder, teilbar_ext_impl};

use crate::contract::Page;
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

#[teilbar_ext_impl(crate::contract::Sidebar)]
impl SidebarView {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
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
        Ok(column)
    }
}
