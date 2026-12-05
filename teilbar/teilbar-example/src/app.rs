use teilbar_ext::{Cx, ExtensionError, UiBuilder, ui_scope};
use teilbar_ui::Padding;

use crate::contract::{App, ContentPoint, HeaderPoint, SidebarPoint, StatusPoint};
use crate::style::DemoStyle;

/// The root shell. It knows point ids and contracts, not concrete types.
pub struct DemoApp;

impl App for DemoApp {
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let style = DemoStyle::default();
        let root_size = ui.max_rect().size();
        let mut ui = ui.styled_column(style.root);
        ui.set_min_size(root_size);

        let child = ui.child();
        let child = cx.extension(HeaderPoint).draw(child).await?;
        ui.add(child);

        ui_scope!(ui.row(0.0, Padding::ZERO), {
            let child = ui.child();
            let child = cx.extension(SidebarPoint).draw(child).await?;
            ui.add(child);

            let child = ui.child();
            let child = cx.extension(ContentPoint).draw(child).await?;
            ui.add(child);
        });

        let status_style = style
            .status
            .with_min_size(egui::vec2(ui.max_rect().width(), 0.0));
        ui_scope!(ui.styled_row(status_style), {
            for status in cx.extensions(StatusPoint)? {
                let text = status.text().await?;
                ui.label_with_style(text, style.muted.clone());
            }
        });

        Ok(ui)
    }
}
