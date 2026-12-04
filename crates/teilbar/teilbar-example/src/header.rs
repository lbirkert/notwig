use teilbar_ext::{ExtensionError, Task};
use teilbar_ui::Padding;

use crate::contract::Header;

/// Top bar extension.
#[derive(Default)]
pub struct HeaderView;

impl Header for HeaderView {
    fn draw(
        &self,
        ui: teilbar_ext::UiBuilder,
    ) -> Task<Result<teilbar_ext::UiBuilder, ExtensionError>> {
        let mut column = ui.column(4.0, Padding::same(10.0));
        column.set_min_size(egui::vec2(0.0, 48.0));
        column.label("Teilbar Example");
        column.label("Everything is an Extension");
        Task::ready(Ok(column))
    }
}
