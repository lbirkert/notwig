//! Application bar extension definition.

use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

use crate::UiFrameState;

/// Draws the application bar.
#[teilbar_ext::teilbar_ext_trait]
pub trait AppBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the application bar. Exactly one implementation is active.
#[teilbar_ext::teilbar_ext_point(PACK, AppBar, id = "notwig.app_bar", count = 1)]
pub struct AppBarEp;

/// Default application bar, drawn from the host's published frame snapshot.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppBar;

impl AppBar for CoreAppBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        let width = ui.available_size().x;
        let mut bar = ui.stack(notwig_ui::ui_layout::Padding::ZERO);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(width, 28.0)),
            notwig_ui::UiColor::rgba(24, 25, 30, 255),
            0.0,
        );
        let mut row = bar.row(6.0, notwig_ui::ui_layout::Padding::symmetric(10.0, 2.0));
        if let Some(state) = cx.state::<UiFrameState>() {
            let title = format!(
                "{}{}  |  {:.1} BPM  |  {}",
                state.project_name,
                if state.status.is_some() { "*" } else { "" },
                state.tempo_bpm,
                state.engine_readout,
            );
            row.label_with_style(
                title,
                notwig_ui::UiTextStyle {
                    font: notwig_ui::UiFont::proportional(11.0),
                    color: notwig_ui::UiColor::rgba(224, 225, 232, 255),
                },
            );
        } else {
            row.label("Notwig");
        }
        bar.add(row);
        ui.add(bar);
        Ok(ui)
    }
}

/// Registers the application bar point and its default implementation.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppBarEp);
    pack.adds(AppBarEp, || CoreAppBar);
}
