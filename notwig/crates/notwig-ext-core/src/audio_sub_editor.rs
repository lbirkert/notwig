//! Audio sub-editor extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn audio sub-editor with a validated panel frame.
#[teilbar_ext_trait]
pub trait AudioSubEditor {
    async fn descriptor(
        &self,
        cx: &ExtensionContext,
    ) -> Result<notwig_ext_core::audio_editor::AudioSubEditorDescriptor, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: notwig_ext_core::audio_editor::AudioSubEditorContext,
    ) -> Result<notwig_ext_core::audio_editor::AudioSubEditorFrame, ExtensionError>;
}

/// Stable key selector for one audio sub-editor.
#[teilbar_ext_key(AudioSubEditor)]
pub struct AudioSubEditorKey<'a>(&'a str);

/// Registers the audio sub-editor key family.
pub fn load(_pack: &mut ExtensionPack) {}
