//! Command palette extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::runtime::RuntimeView;
use crate::state::AppUiState;
use notwig_core::ProjectDoc;
use teilbar::prelude::*;
use teilbar_ui::UiBuilder;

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
        cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = cx.extension(crate::AppDocumentEp).get().await?;
        let runtime = cx.extension(crate::AppRuntimeEp).get().await?;
        let mut ui_state = cx.extension(crate::AppUiStateEp).get().await?;
        self.draw_pane(&mut ui, &mut ui_state, &doc, &runtime);
        cx.extension(crate::AppUiStateEp).set(ui_state).await?;
        Ok(ui)
    }
}

/// Registers the command palette point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(CommandPaletteEp);
    pack.adds(CommandPaletteEp, || CoreCommandPalette);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreCommandPalette {
    fn draw_pane(
        &self,
        ui: &mut UiBuilder,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) {
        state.command_palette_builder(ui, doc, runtime);
    }
}
