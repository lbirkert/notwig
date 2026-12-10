//! Bottom region of the audio editor extension definition.

use teilbar_ext::ExtensionPack;

/// Draws the audio editor bottom panel through a guest-owned `UiBuilder`.
#[teilbar_ext::teilbar_ext_trait]
pub trait AudioEditorBottomPanel {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the audio editor bottom panel.
#[teilbar_ext::teilbar_ext_point(
    PACK,
    AudioEditorBottomPanel,
    id = "notwig.audio_editor_bottom_panel",
    count = 1
)]
pub struct AudioEditorBottomPanelEp;

/// Default host implementation of the audio editor bottom panel.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditorBottomPanel;

impl AudioEditorBottomPanel for CoreAudioEditorBottomPanel {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the audio editor bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorBottomPanelEp);
    pack.adds(AudioEditorBottomPanelEp, || CoreAudioEditorBottomPanel);
}
