//! Command palette extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the command palette.
#[teilbar_ext_trait]
pub trait CommandPalette {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the command palette. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, CommandPalette, count = 1)]
pub struct CommandPaletteEp;

/// Core implementation: draws the command palette directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreCommandPalette;

impl CommandPalette for CoreCommandPalette {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        ::core::future::ready(()).await;
        crate::shell::views::shell::chrome_drawers::CommandPaletteDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the command palette point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandPaletteEp);
    pack.adds(CommandPaletteEp, || CoreCommandPalette);
}
