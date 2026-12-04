use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use notwig_core::dsp::DeviceSpec;
use notwig_ext_api::{
    AudioSubEditorDescriptor, BottomPanelDescriptor, CommandDescriptor, ExtensionInfo,
    ExtensionManifest, ExtensionPointDescriptor, ExtensionStatus,
};
use wasmtime::Module;

use crate::abi::{ExtensionEngines, ExtensionInstance as WasmInstance};
use crate::call_state::HostCallState;
use crate::contributions;
use crate::error::ExtensionError;
use crate::native::NativeLibrary;

pub(crate) enum ExtensionRuntime {
    Wasm(Module),
    Native(Arc<NativeLibrary>),
}

impl ExtensionRuntime {
    pub(crate) fn preload(
        &self,
        engines: &ExtensionEngines,
        extension_id: &str,
    ) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(module) => {
                // `instantiate_preload` already runs the preload phase. The
                // throwaway instance validates it before activation creates a
                // fresh instance for the load phase.
                WasmInstance::instantiate_preload(
                    engines.engine(),
                    module,
                    extension_id,
                    Arc::new(HostCallState::default()),
                )?;
                Ok(())
            }
            Self::Native(library) => library.preload(),
        }
    }

    pub(crate) fn load(&self) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(_) => Ok(()),
            Self::Native(library) => library.load_phase(),
        }
    }
}

pub(crate) struct LoadedExtension {
    pub(crate) dir: PathBuf,
    pub(crate) manifest: ExtensionManifest,
    pub(crate) enabled: bool,
    pub(crate) runtime: Option<ExtensionRuntime>,
    pub(crate) specs: Vec<DeviceSpec>,
    pub(crate) commands: Vec<CommandDescriptor>,
    pub(crate) command_targets: BTreeMap<String, String>,
    pub(crate) audio_sub_editors: Vec<AudioSubEditorDescriptor>,
    pub(crate) audio_sub_editor_targets: BTreeMap<String, String>,
    pub(crate) bottom_panels: Vec<BottomPanelDescriptor>,
    pub(crate) bottom_panel_targets: BTreeMap<String, String>,
    pub(crate) points: Vec<ExtensionPointDescriptor>,
    pub(crate) typed_implementations: Vec<String>,
    pub(crate) typed_interfaces: Vec<notwig_ext_api::TypedInterfaceDescriptor>,
    pub(crate) status: ExtensionStatus,
    pub(crate) error: Option<String>,
}

pub(crate) struct LoadedExtensions {
    pub(crate) engines: Arc<ExtensionEngines>,
    pub(crate) by_id: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_implementation: BTreeMap<String, String>,
    pub(crate) by_type: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_command: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_command_target: BTreeMap<String, String>,
    pub(crate) by_audio_sub_editor: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_audio_sub_editor_target: BTreeMap<String, String>,
    pub(crate) by_bottom_panel: BTreeMap<String, Arc<LoadedExtension>>,
    pub(crate) by_bottom_panel_target: BTreeMap<String, String>,
    pub(crate) commands: BTreeMap<String, CommandDescriptor>,
    pub(crate) audio_sub_editors: BTreeMap<String, AudioSubEditorDescriptor>,
    pub(crate) bottom_panels: BTreeMap<String, BottomPanelDescriptor>,
    pub(crate) points: BTreeMap<String, ExtensionPointDescriptor>,
    pub(crate) infos: Vec<ExtensionInfo>,
}

impl LoadedExtensions {
    pub(crate) fn find_type(&self, type_id: &str) -> Option<&Arc<LoadedExtension>> {
        self.by_type.get(type_id)
    }

    pub(crate) fn find_command(&self, command_id: &str) -> Option<&Arc<LoadedExtension>> {
        self.by_command.get(command_id)
    }

    pub(crate) fn find_audio_sub_editor(&self, editor_id: &str) -> Option<&Arc<LoadedExtension>> {
        self.by_audio_sub_editor.get(editor_id)
    }

    pub(crate) fn find_bottom_panel(&self, panel_id: &str) -> Option<&Arc<LoadedExtension>> {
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
