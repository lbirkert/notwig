//! Audio sub-editor extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn audio sub-editor with a validated panel frame.
#[teilbar_ext_trait]
pub trait AudioSubEditor {
    async fn descriptor(
        &self,
        cx: &ExtensionContext,
    ) -> Result<
        notwig_ext_core::extensions::extension_audio::AudioSubEditorDescriptor,
        ExtensionError,
    >;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: notwig_ext_core::extensions::extension_audio::AudioSubEditorContext,
    ) -> Result<notwig_ext_core::extensions::extension_audio::AudioSubEditorFrame, ExtensionError>;
}

/// Stable host point id for audio sub-editors.
#[teilbar_ext_point(
    PACK,
    AudioSubEditor,
    count = 0..
)]
pub struct AudioSubEditorEp;

/// Registers the audio sub-editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioSubEditorEp);
}
