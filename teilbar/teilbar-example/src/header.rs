use teilbar_ext::{ExtensionError, Task};

use crate::contract::Header;
use crate::style::DemoStyle;

/// Top bar extension.
#[derive(Default)]
pub struct HeaderView;

impl Header for HeaderView {
    fn draw(
        &self,
        ui: teilbar_ext::UiBuilder,
    ) -> Task<Result<teilbar_ext::UiBuilder, ExtensionError>> {
        let style = DemoStyle::default();
        let header_style = style
            .header
            .with_min_size(egui::vec2(ui.max_rect().width(), 76.0));
        let mut column = ui.styled_column(header_style);
        column.label_with_style("Teilbar Example", style.title.clone());
        column.label_with_style("Everything is an Extension", style.muted.clone());
        Task::ready(Ok(column))
    }
}
