use std::sync::Arc;

use notwig_core::dsp::DeviceSpec;
use notwig_core::{ParamId, ParamValue};
use notwig_ext_api::{
    AudioSubEditorContext, AudioSubEditorFrame, BottomPanelContext, BottomPanelFrame,
    CommandContext, CommandEffect, DeviceDrawContext, ExtensionRegistrations, PanelFrame,
    RuntimeRequest, RuntimeResponse, TaskPoll, UiAssets,
};

use crate::abi::{ExtensionEngines, ExtensionInstance as WasmInstance};
use crate::call_state::{HostCallState, QueuedCall};
use crate::compiled::ExtensionRuntime;
use crate::error::ExtensionError;
use crate::native::NativeInstance;

/// A device instance backed by either a WASM module or a native library.
pub(crate) enum ExtensionInstance {
    Wasm(WasmInstance),
    Native(NativeInstance),
}

#[allow(dead_code)] // Legacy synchronous ABI methods remain for older packages.
impl ExtensionInstance {
    pub(crate) fn instantiate(
        runtime: &ExtensionRuntime,
        engines: &ExtensionEngines,
        extension_id: &str,
    ) -> Result<Self, ExtensionError> {
        Self::instantiate_with_calls(
            runtime,
            engines,
            extension_id,
            std::sync::Arc::new(HostCallState::default()),
        )
    }

    pub(crate) fn instantiate_with_calls(
        runtime: &ExtensionRuntime,
        engines: &ExtensionEngines,
        extension_id: &str,
        calls: std::sync::Arc<HostCallState>,
    ) -> Result<Self, ExtensionError> {
        match runtime {
            ExtensionRuntime::Wasm(module) => Ok(Self::Wasm(WasmInstance::instantiate(
                engines.engine(),
                module,
                extension_id,
                calls,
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

    pub(crate) fn update_assets(&mut self, assets: &UiAssets) -> Result<(), ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.update_assets(assets),
            Self::Native(instance) => instance.update_assets(assets),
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

    #[allow(dead_code)]
    pub(crate) fn start_task(
        &mut self,
        host_task: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.start_task(host_task, request),
            Self::Native(instance) => instance.start_task(host_task, request),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn run_task(&mut self, request: &RuntimeRequest) -> Result<Vec<u8>, ExtensionError> {
        let task = self.start_task(0, request)?;
        let result = match self.poll_task(task) {
            Ok(TaskPoll::Ready(bytes)) => Ok(bytes),
            Ok(TaskPoll::Error(error)) => Err(ExtensionError::Abi(error.message)),
            Ok(TaskPoll::Pending) => Err(ExtensionError::Abi(
                "descriptor task attempted a host call".into(),
            )),
            Err(error) => Err(error),
        };
        self.release_task(task);
        result
    }

    pub(crate) fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        match self {
            Self::Wasm(instance) => instance.poll_task(task),
            Self::Native(instance) => instance.poll_task(task),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn release_task(&mut self, task: u64) {
        match self {
            Self::Wasm(instance) => instance.release_task(task),
            Self::Native(instance) => instance.release_task(task),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn host_calls(&self) -> std::sync::Arc<HostCallState> {
        match self {
            Self::Wasm(instance) => instance.host_calls(),
            Self::Native(instance) => instance.host_calls(),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn take_host_calls(&self) -> Vec<QueuedCall> {
        match self {
            Self::Wasm(instance) => instance.take_host_calls(),
            Self::Native(instance) => instance.take_host_calls(),
        }
    }

    #[allow(dead_code)]
    pub(crate) fn complete_host_call(&self, call: u64, reply: TaskPoll) {
        match self {
            Self::Wasm(instance) => instance.complete_host_call(call, reply),
            Self::Native(instance) => instance.complete_host_call(call, reply),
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
