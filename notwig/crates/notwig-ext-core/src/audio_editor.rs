//! Audio editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::regions::AudioEditorBottomPanelRegion;
use teilbar::prelude::*;

/// Draws the audio editor.
#[teilbar_ext_trait]
pub trait AudioEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the audio editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, AudioEditor, count = 1)]
pub struct AudioEditorEp;

/// Core implementation: draws the audio editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditor;

impl AudioEditor for CoreAudioEditor {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderAudioEditorRegion.draw(state, ui))
        })
    }
}

/// Registers the audio editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorEp);
    pack.adds(AudioEditorEp, || CoreAudioEditor);
}
