use teilbar_ext::{ExtensionError, UiBuilder};

use crate::ext_core::contract::Header;
use crate::ext_core::style::DemoStyle;

/// Top bar extension.
#[derive(Default)]
pub struct HeaderView;

impl Header for HeaderView {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let style = DemoStyle::default();
        let header_style = style
            .header
            .with_min_size(egui::vec2(ui.max_rect().width(), 76.0));
        let mut ui = ui.styled_column(header_style);
        ui.label_with_style("Teilbar Example", style.title.clone());
        ui.label_with_style("Everything is an Extension", style.muted.clone());
        Ok(ui)
    }
}
