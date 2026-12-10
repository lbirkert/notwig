//! Status bar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::UiFrameState;
use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

/// Draws the status bar.
#[teilbar_ext::teilbar_ext_trait]
pub trait StatusBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the status bar. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, StatusBar, id = "notwig.status_bar", count = 1)]
pub struct StatusBarEp;

/// Default host implementation of the status bar.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreStatusBar;

impl StatusBar for CoreStatusBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        let width = ui.available_size().x;
        let mut bar = ui.stack(notwig_ui::ui_layout::Padding::ZERO);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(width, 40.0)),
            notwig_ui::UiColor::rgba(24, 25, 30, 255),
            0.0,
        );
        let mut row = bar.row(8.0, notwig_ui::ui_layout::Padding::symmetric(10.0, 6.0));
        if let Some(state) = cx.state::<UiFrameState>() {
            let cpu = state
                .cpu_load
                .map_or_else(|| "--".to_owned(), |load| format!("{load:.1}%"));
            let status = state.status.as_deref().unwrap_or("Ready");
            row.label_with_style(
                format!("{status}   |   CPU {cpu}"),
                notwig_ui::UiTextStyle {
                    font: notwig_ui::UiFont::proportional(11.0),
                    color: notwig_ui::UiColor::rgba(180, 183, 194, 255),
                },
            );
        } else {
            row.label("Ready");
        }
        bar.add(row);
        ui.add(bar);
        Ok(ui)
    }
}

/// Registers the status bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(StatusBarEp);
    pack.adds(StatusBarEp, || CoreStatusBar);
}
