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
    async fn draw(&self, cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let style = DemoStyle::default();
        let mut column = ui.styled_column(style.root);
        column.set_min_size(ui.max_rect().size());

        let child = column.child();
        let child = cx.extension(EP_HEADER).draw(child).await?;
        column.add(child);

        let mut row = column.row(0.0, Padding::ZERO);

        let child = row.child();
        let child = cx.extension(EP_SIDEBAR).draw(child).await?;
        row.add(child);

        let child = row.child();
        let child = cx.extension(EP_CONTENT).draw(child).await?;
        row.add(child);

        column.add(row);

        let status_style = style
            .status
            .with_min_size(egui::vec2(column.max_rect().width(), 0.0));
        let mut footer = column.styled_row(status_style);
        for status in cx.extensions(EP_STATUS)? {
            let text = status.text().await?;
            footer.label_with_style(text, style.muted.clone());
        }
        column.add(footer);

        ui.add(column);
        Ok(ui)
    }
}
