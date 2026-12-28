//! Bottom region of the audio editor extension definition.

use crate::PACK;
use crate::prelude::*;

/// Draws the audio editor bottom panel through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait AudioEditorBottomPanel {
    fn draw(&self, cx: &ExtensionContext, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the audio editor bottom panel.
#[teilbar_ext_point(PACK, AudioEditorBottomPanel, count = 1)]
pub struct AudioEditorBottomPanelEp;

/// Registers the audio editor bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorBottomPanelEp);
    pack.adds(AudioEditorBottomPanelEp, || {
        crate::audio_editor::CoreAudioEditor
    });
}
