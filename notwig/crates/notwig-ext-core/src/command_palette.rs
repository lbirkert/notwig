//! Command palette extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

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
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the command palette point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandPaletteEp);
    pack.adds(CommandPaletteEp, || CoreCommandPalette);
}
