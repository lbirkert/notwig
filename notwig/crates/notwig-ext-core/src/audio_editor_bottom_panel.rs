//! Bottom region of the audio editor extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the audio editor bottom panel through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait AudioEditorBottomPanel {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the audio editor bottom panel.
#[teilbar_ext_point(PACK, AudioEditorBottomPanel, count = 1)]
pub struct AudioEditorBottomPanelEp;

/// Default host implementation of the audio editor bottom panel.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditorBottomPanel;

impl AudioEditorBottomPanel for CoreAudioEditorBottomPanel {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(
                crate::audio_editor::CoreAudioEditor::default().draw_region(state, ui)
            ))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the audio editor bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorBottomPanelEp);
    pack.adds(AudioEditorBottomPanelEp, || CoreAudioEditorBottomPanel);
}
