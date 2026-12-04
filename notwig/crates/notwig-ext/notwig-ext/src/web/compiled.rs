use std::collections::BTreeMap;
use std::sync::Arc;

use notwig_core::dsp::DeviceSpec;
use notwig_ext_api::{
    AudioSubEditorDescriptor, BottomPanelDescriptor, CommandDescriptor, ExtensionInfo,
    ExtensionManifest, ExtensionPointDescriptor,
};

use crate::contributions;

pub(crate) struct WebLoadedExtension {
    pub(crate) manifest: ExtensionManifest,
    pub(crate) module: js_sys::WebAssembly::Module,
    pub(crate) specs: Vec<DeviceSpec>,
    pub(crate) commands: Vec<CommandDescriptor>,
    pub(crate) audio_sub_editors: Vec<AudioSubEditorDescriptor>,
    pub(crate) bottom_panels: Vec<BottomPanelDescriptor>,
    pub(crate) points: Vec<ExtensionPointDescriptor>,
    pub(crate) typed_implementations: Vec<String>,
    pub(crate) command_targets: BTreeMap<String, String>,
    pub(crate) audio_sub_editor_targets: BTreeMap<String, String>,
    pub(crate) bottom_panel_targets: BTreeMap<String, String>,
    pub(crate) info: ExtensionInfo,
}

pub(crate) struct WebLoadedExtensions {
    pub(crate) by_id: BTreeMap<String, Arc<WebLoadedExtension>>,
    pub(crate) by_implementation: BTreeMap<String, String>,
    pub(crate) by_type: BTreeMap<String, Arc<WebLoadedExtension>>,
    pub(crate) by_command: BTreeMap<String, Arc<WebLoadedExtension>>,
    pub(crate) by_command_target: BTreeMap<String, String>,
    pub(crate) by_audio_sub_editor: BTreeMap<String, Arc<WebLoadedExtension>>,
    pub(crate) by_audio_sub_editor_target: BTreeMap<String, String>,
    pub(crate) by_bottom_panel: BTreeMap<String, Arc<WebLoadedExtension>>,
    pub(crate) by_bottom_panel_target: BTreeMap<String, String>,
    pub(crate) commands: BTreeMap<String, CommandDescriptor>,
    pub(crate) audio_sub_editors: BTreeMap<String, AudioSubEditorDescriptor>,
    pub(crate) bottom_panels: BTreeMap<String, BottomPanelDescriptor>,
    pub(crate) points: BTreeMap<String, ExtensionPointDescriptor>,
    pub(crate) infos: Vec<ExtensionInfo>,
}

impl WebLoadedExtensions {
    pub(crate) fn find_type(&self, type_id: &str) -> Option<&Arc<WebLoadedExtension>> {
        self.by_type.get(type_id)
    }

    pub(crate) fn find_command(&self, command_id: &str) -> Option<&Arc<WebLoadedExtension>> {
        self.by_command.get(command_id)
    }

    pub(crate) fn find_audio_sub_editor(
        &self,
        editor_id: &str,
    ) -> Option<&Arc<WebLoadedExtension>> {
        self.by_audio_sub_editor.get(editor_id)
    }

    pub(crate) fn find_bottom_panel(&self, panel_id: &str) -> Option<&Arc<WebLoadedExtension>> {
        self.by_bottom_panel.get(panel_id)
    }

    pub(crate) fn commands(&self) -> Vec<CommandDescriptor> {
        self.commands.values().cloned().collect()
    }

    pub(crate) fn audio_sub_editors(&self) -> Vec<AudioSubEditorDescriptor> {
        let mut editors: Vec<_> = self.audio_sub_editors.values().cloned().collect();
        contributions::sort_audio_sub_editors(&mut editors);
        editors
    }

    pub(crate) fn bottom_panels(&self) -> Vec<BottomPanelDescriptor> {
        self.bottom_panels.values().cloned().collect()
    }

    pub(crate) fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.points.values().cloned().collect()
    }

    pub(crate) fn specs(&self) -> Vec<DeviceSpec> {
        contributions::deduplicated_specs(
            self.by_type
                .values()
                .flat_map(|extension| extension.specs.iter()),
        )
    }
}
