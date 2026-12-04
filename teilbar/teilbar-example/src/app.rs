use teilbar_ext::{Cx, ExtensionError, UiBuilder, teilbar_ext_impl};
use teilbar_ui::Padding;

use crate::contract::{
    Content, EP_CONTENT, EP_HEADER, EP_SIDEBAR, EP_STATUS, Header, Sidebar, Status,
};
use crate::style::DemoStyle;

/// The root shell. It knows point ids and contracts, not concrete types.
pub struct DemoApp;

#[teilbar_ext_impl(crate::contract::App)]
impl DemoApp {
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let style = DemoStyle::default();
        let root_size = ui.max_rect().size();
        let mut ui = ui.styled_column(style.root);
        ui.set_min_size(root_size);

        let child = ui.child();
        let child = cx.extension(EP_HEADER).draw(child).await?;
        ui.add(child);

        ui.add({
            let mut ui = ui.row(0.0, Padding::ZERO);

            let child = ui.child();
            let child = cx.extension(EP_SIDEBAR).draw(child).await?;
            ui.add(child);

            let child = ui.child();
            let child = cx.extension(EP_CONTENT).draw(child).await?;
            ui.add(child);

            ui
        });

        let status_style = style
            .status
            .with_min_size(egui::vec2(ui.max_rect().width(), 0.0));
        ui.add({
            let mut ui = ui.styled_row(status_style);
            for status in cx.extensions(EP_STATUS)? {
                let text = status.text().await?;
                ui.label_with_style(text, style.muted.clone());
            }
            ui
        });

        Ok(ui)
    }
}
