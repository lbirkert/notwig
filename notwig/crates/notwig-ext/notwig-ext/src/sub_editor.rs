use std::sync::Arc;

use notwig_ext_api::{
    AudioSubEditorContext, AudioSubEditorExtensionRequest, AudioSubEditorExtensionResponse,
    AudioSubEditorFrame, AudioSubEditorHost, EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR,
    ExtensionCapability, RemoteTarget, RuntimeRequest,
};

use crate::compiled::LoadedExtensions;
use crate::host_runtime::HostRuntime;

/// Host-side drawer for extension-rendered audio sub-editors.
///
/// The guest instance is stable per extension, so switching clips or editors
/// preserves the guest's view state.
pub struct ExtensionAudioSubEditorHost {
    loaded: Arc<LoadedExtensions>,
    runtime: HostRuntime,
}

impl ExtensionAudioSubEditorHost {
    pub(crate) fn new(loaded: Arc<LoadedExtensions>, runtime: HostRuntime) -> Self {
        Self { loaded, runtime }
    }
}

impl AudioSubEditorHost for ExtensionAudioSubEditorHost {
    fn draw_audio_sub_editor(
        &mut self,
        editor_id: &str,
        context: &AudioSubEditorContext,
    ) -> Option<AudioSubEditorFrame> {
        let extension = self.loaded.find_audio_sub_editor(editor_id)?;
        if !extension
            .manifest
            .has_capability(ExtensionCapability::AudioEditor)
        {
            return None;
        }
        extension
            .audio_sub_editors
            .iter()
            .find(|editor| editor.id == editor_id)?;
        let implementation_id = self.loaded.by_audio_sub_editor_target.get(editor_id)?;
        let trait_hash = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.hash()?;
        let abi_version = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.abi_version()?;
        let payload = notwig_ext_api::bitcode::serialize(&AudioSubEditorExtensionRequest::draw {
            context: context.clone(),
        })
        .ok()?;
        let request = RuntimeRequest {
            target: RemoteTarget::new(implementation_id.clone(), 1),
            trait_hash,
            abi_version,
            method: "draw".to_owned(),
            payload,
        };
        let payload = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .start_root(&extension.manifest.id, request)
            .ok()?;
        let response: AudioSubEditorExtensionResponse =
            notwig_ext_api::bitcode::deserialize(&payload).ok()?;
        let AudioSubEditorExtensionResponse::draw(result) = response else {
            return None;
        };
        result.ok()
    }
}
