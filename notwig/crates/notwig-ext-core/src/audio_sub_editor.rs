//! Audio sub-editor extension definition.

use teilbar_ext::ExtensionPack;

/// Extension-drawn audio sub-editor with a validated panel frame.
#[teilbar_ext::teilbar_ext_trait]
pub trait AudioSubEditor {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<
        notwig_ext_core::extensions::extension_audio::AudioSubEditorDescriptor,
        ::teilbar_ext::ExtensionError,
    >;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_ext_core::extensions::extension_audio::AudioSubEditorContext,
    ) -> Result<
        notwig_ext_core::extensions::extension_audio::AudioSubEditorFrame,
        ::teilbar_ext::ExtensionError,
    >;
}

/// Stable host point id for audio sub-editors.
#[teilbar_ext::teilbar_ext_point(
    PACK,
    AudioSubEditor,
    id = "notwig.audio_editor.sub_editor",
    count = 0..
)]
pub struct AudioSubEditorEp;

/// Registers the audio sub-editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioSubEditorEp);
}
