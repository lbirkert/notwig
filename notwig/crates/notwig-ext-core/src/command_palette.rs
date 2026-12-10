//! Command palette extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::UiFrameState;
use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

/// Draws the command palette.
#[teilbar_ext::teilbar_ext_trait]
pub trait CommandPalette {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the command palette. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, CommandPalette, id = "notwig.command_palette", count = 1)]
pub struct CommandPaletteEp;

/// Default host implementation of the command palette.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreCommandPalette;

impl CommandPalette for CoreCommandPalette {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        if cx
            .state::<UiFrameState>()
            .is_none_or(|state| !state.show_command_palette)
        {
            ::core::future::ready(()).await;
            return Ok(ui);
        }
        let size = vec2(360.0, 120.0);
        let mut panel = ui.stack(notwig_ui::ui_layout::Padding::same(8.0));
        panel.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            notwig_ui::UiColor::rgba(32, 33, 40, 255),
            4.0,
        );
        panel.label("Commands");
        ui.add(panel);
        Ok(ui)
    }
}

/// Registers the command palette point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandPaletteEp);
    pack.adds(CommandPaletteEp, || CoreCommandPalette);
}
