use teilbar_ext::{Cx, ExtensionError, UiBuilder};
use tracing::info;

use crate::ext_core::contract::{NavigationEp, Page, Sidebar};
use crate::ext_core::style::DemoStyle;

/// Left navigation extension.
pub struct SidebarView;

impl Sidebar for SidebarView {
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let style = DemoStyle::default();
        let sidebar_style = style.sidebar.with_min_size(egui::vec2(220.0, 360.0));
        let mut ui = ui.styled_column(sidebar_style);
        ui.label_with_style("NAVIGATION", style.nav.clone());
        ui.spacer(egui::vec2(0.0, 2.0));

        let navigation = cx.extension(NavigationEp);
        let selected = navigation.page().await?;
        if ui
            .button_selectable_with_id("nav.home", "Home", selected == Page::Home)
            .clicked()
        {
            info!("navigation button clicked: Home");
            eprintln!("SIDEBAR: clicked Home");
            navigation.select(Page::Home).await?;
        }
        if ui
            .button_selectable_with_id("nav.extensions", "Extensions", selected == Page::Extensions)
            .clicked()
        {
            info!("navigation button clicked: Extensions");
            eprintln!("SIDEBAR: clicked Extensions");
            navigation.select(Page::Extensions).await?;
        }
        Ok(ui)
    }
}
