//! Top toolbar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::UiFrameState;
use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

/// Draws the top toolbar.
#[teilbar_ext::teilbar_ext_trait]
pub trait TopBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the top toolbar. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, TopBar, id = "notwig.top_bar", count = 1)]
pub struct TopBarEp;

/// Default host implementation of the top toolbar.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreTopBar;

impl TopBar for CoreTopBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        let width = ui.available_size().x;
        let mut bar = ui.stack(notwig_ui::ui_layout::Padding::ZERO);
        bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(width, 34.0)),
            notwig_ui::UiColor::rgba(30, 31, 37, 255),
            0.0,
        );
        let mut row = bar.row(6.0, notwig_ui::ui_layout::Padding::symmetric(10.0, 4.0));
        if let Some(state) = cx.state::<UiFrameState>() {
            let transport = if state.playing { "Stop" } else { "Play" };
            row.label_with_style(
                format!("{transport}   {:.2} bar", state.playhead_beats / 4.0),
                notwig_ui::UiTextStyle {
                    font: notwig_ui::UiFont::proportional(12.0),
                    color: notwig_ui::UiColor::rgba(224, 225, 232, 255),
                },
            );
        } else {
            row.label("Play");
        }
        bar.add(row);
        ui.add(bar);
        Ok(ui)
    }
}

/// Registers the top toolbar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(TopBarEp);
    pack.adds(TopBarEp, || CoreTopBar);
}
