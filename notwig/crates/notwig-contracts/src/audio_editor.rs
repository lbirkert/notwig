//! Versioned audio-editor sub-editor contribution contract.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;

pub use notwig_core::AUDIO_SUB_EDITOR_POINT;
pub use notwig_core::extension_audio::*;

/// Built-in typed extension point for audio sub-editor implementations.
pub const EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR: ExtensionPoint<dyn AudioSubEditorExtension> =
    ExtensionPoint::typed(notwig_core::AUDIO_SUB_EDITOR_POINT);

/// Author-facing extension-drawn audio-editor sub-editor.
#[notwig_ext_api::notwig_ext_trait]
pub trait AudioSubEditorExtension {
    async fn descriptor(&self) -> Result<AudioSubEditorDescriptor, ExtensionError>;

    async fn draw(
        &self,
        context: AudioSubEditorContext,
    ) -> Result<AudioSubEditorFrame, ExtensionError>;
}
