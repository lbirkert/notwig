use std::sync::Arc;

use notwig_core::dsp::DeviceSpec;
use notwig_core::{ParamId, ParamValue};
use notwig_ext_api::{
    AudioSubEditorContext, AudioSubEditorFrame, BottomPanelContext, BottomPanelFrame,
    CommandContext, CommandEffect, DeviceDrawContext, ExtensionRegistrations, PanelFrame,
    RuntimeRequest, RuntimeResponse,
};

use crate::abi::{ExtensionEngines, ExtensionInstance as WasmInstance};
use crate::compiled::ExtensionRuntime;
use crate::error::ExtensionError;
use crate::native::NativeInstance;

/// A device instance backed by either a WASM module or a native library.
pub(crate) enum ExtensionInstance {
    Wasm(WasmInstance),
    Native(NativeInstance),
}

impl ExtensionInstance {
    pub(crate) fn instantiate(
        runtime: &ExtensionRuntime,
        engines: &ExtensionEngines,
        extension_id: &str,
    ) -> Result<Self, ExtensionError> {
        match runtime {
            ExtensionRuntime::Wasm(module) => Ok(Self::Wasm(WasmInstance::instantiate(
                engines.engine(),
                module,
                extension_id,
            )?)),
            ExtensionRuntime::Native(library) => {
                Ok(Self::Native(NativeInstance::new(Arc::clone(library))))
            }
        }
    }

    pub(crate) fn describe(&mut self, type_id: &str) -> Result<DeviceSpec, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.describe(type_id),
            Self::Native(instance) => instance.describe(type_id),
        }
    }

    pub(crate) fn create_device(&mut self, type_id: &str) -> Result<i32, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.create_device(type_id),
            Self::Native(instance) => instance.create_device(type_id),
        }
    }

    pub(crate) fn set_param(
        &mut self,
        handle: i32,
        param_id: ParamId,
        value: &ParamValue,
    ) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.set_param(handle, param_id, value),
            Self::Native(instance) => instance.set_param(handle, param_id, value),
        }
    }

    pub(crate) fn create_audio_sub_editor(
        &mut self,
        renderer: &str,
    ) -> Result<i32, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.create_audio_sub_editor(renderer),
            Self::Native(instance) => instance.create_audio_sub_editor(renderer),
        }
    }

    pub(crate) fn destroy_audio_sub_editor(&mut self, handle: i32) {
        match self {
            Self::Wasm(instance) => instance.destroy_audio_sub_editor(handle),
            Self::Native(instance) => instance.destroy_audio_sub_editor(handle),
        }
    }

    pub(crate) fn draw_audio_sub_editor(
        &mut self,
        handle: i32,
        context: &AudioSubEditorContext,
    ) -> Result<AudioSubEditorFrame, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.draw_audio_sub_editor(handle, context),
            Self::Native(instance) => instance.draw_audio_sub_editor(handle, context),
        }
    }

    pub(crate) fn draw_panel(
        &mut self,
        handle: i32,
        context: &DeviceDrawContext,
    ) -> Result<PanelFrame, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.draw_panel(handle, context),
            Self::Native(instance) => instance.draw_panel(handle, context),
        }
    }

    pub(crate) fn create_bottom_panel(&mut self, panel_id: &str) -> Result<i32, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.create_bottom_panel(panel_id),
            Self::Native(instance) => instance.create_bottom_panel(panel_id),
        }
    }

    pub(crate) fn destroy_bottom_panel(&mut self, handle: i32) {
        match self {
            Self::Wasm(instance) => instance.destroy_bottom_panel(handle),
            Self::Native(instance) => instance.destroy_bottom_panel(handle),
        }
    }

    pub(crate) fn draw_bottom_panel(
        &mut self,
        handle: i32,
        context: &BottomPanelContext,
    ) -> Result<BottomPanelFrame, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.draw_bottom_panel(handle, context),
            Self::Native(instance) => instance.draw_bottom_panel(handle, context),
        }
    }

    pub(crate) fn registrations(
        &mut self,
    ) -> Result<Option<ExtensionRegistrations>, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.registrations(),
            Self::Native(instance) => instance.registrations(),
        }
    }

    pub(crate) fn invoke(
        &mut self,
        request: &RuntimeRequest,
    ) -> Result<RuntimeResponse, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.invoke(request),
            Self::Native(instance) => instance.invoke(request),
        }
    }

    pub(crate) fn execute_command(
        &mut self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.execute_command(id, context),
            Self::Native(instance) => instance.execute_command(id, context),
        }
    }
}
