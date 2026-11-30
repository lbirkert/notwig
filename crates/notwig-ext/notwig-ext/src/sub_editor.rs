use std::collections::BTreeMap;
use std::sync::Arc;

use notwig_ext_api::{
    AudioSubEditorContext, AudioSubEditorExtensionRequest, AudioSubEditorExtensionResponse,
    AudioSubEditorFrame, AudioSubEditorHost, EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR,
    ExtensionCapability, RemoteTarget, RuntimeRequest,
};

use crate::compiled::LoadedExtensions;
use crate::instance::ExtensionInstance;

struct UiInstance {
    instance: ExtensionInstance,
    handle: i32,
}

impl Drop for UiInstance {
    fn drop(&mut self) {
        self.instance.destroy_audio_sub_editor(self.handle);
    }
}

/// Host-side drawer for extension-rendered audio sub-editors.
///
/// Instances are keyed by clip and contribution id so switching away from a
/// custom editor and back preserves its view state.
pub struct ExtensionAudioSubEditorHost {
    loaded: Arc<LoadedExtensions>,
    instances: BTreeMap<String, UiInstance>,
    typed_instances: BTreeMap<String, ExtensionInstance>,
}

impl ExtensionAudioSubEditorHost {
    pub(crate) fn new(loaded: Arc<LoadedExtensions>) -> Self {
        Self {
            loaded,
            instances: BTreeMap::new(),
            typed_instances: BTreeMap::new(),
        }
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
        if let Some(implementation_id) = self.loaded.by_audio_sub_editor_target.get(editor_id) {
            let runtime = extension.runtime.as_ref()?;
            let trait_hash = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.hash()?;
            let abi_version = EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR.abi_version()?;
            let payload =
                notwig_ext_api::bitcode::serialize(&AudioSubEditorExtensionRequest::draw {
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
            let instance = match self.typed_instances.entry(extension.manifest.id.clone()) {
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::btree_map::Entry::Vacant(entry) => {
                    let instance = ExtensionInstance::instantiate(
                        runtime,
                        &self.loaded.engines,
                        &extension.manifest.id,
                    )
                    .map_err(|error| {
                        tracing::warn!(
                            extension = %extension.manifest.id,
                            editor = editor_id,
                            error = %error,
                            "could not create typed audio sub-editor instance"
                        );
                        error
                    })
                    .ok()?;
                    entry.insert(instance)
                }
            };
            let payload = instance.invoke(&request).ok()?.into_result().ok()?;
            let response: AudioSubEditorExtensionResponse =
                notwig_ext_api::bitcode::deserialize(&payload).ok()?;
            let AudioSubEditorExtensionResponse::draw(result) = response else {
                return None;
            };
            return result.ok();
        }
        let runtime = extension.runtime.as_ref()?;
        let key = format!("{}:{}", context.clip_id, editor_id);
        if !self.instances.contains_key(&key) {
            let mut instance = ExtensionInstance::instantiate(
                runtime,
                &self.loaded.engines,
                &extension.manifest.id,
            )
            .map_err(|error| {
                tracing::warn!(
                    extension = %extension.manifest.id,
                    editor = editor_id,
                    error = %error,
                    "could not create extension audio sub-editor instance"
                );
                error
            })
            .ok()?;
            let handle = instance.create_audio_sub_editor(editor_id).ok()?;
            self.instances
                .insert(key.clone(), UiInstance { instance, handle });
        }
        let result = {
            let ui = self.instances.get_mut(&key)?;
            ui.instance.draw_audio_sub_editor(ui.handle, context)
        };
        match result {
            Ok(frame) => Some(frame),
            Err(error) => {
                tracing::warn!(
                    extension = %extension.manifest.id,
                    editor = editor_id,
                    clip = %context.clip_id,
                    error = %error,
                    "extension audio sub-editor draw failed"
                );
                None
            }
        }
    }
}
