//! WASM instance lifecycle: instantiation and per-export ABI calls.

use std::sync::Arc;

use notwig_core::ParamValue;
use notwig_ext_api::{
    ABI_VERSION, AudioSubEditorContext, AudioSubEditorFrame, BottomPanelContext, BottomPanelFrame,
    CommandContext, CommandEffect, DeviceDrawContext, ExtensionRegistrations, MAX_COMMAND_EDITS,
    MAX_OUTPUT_BYTES, MAX_PANEL_FRAME_BYTES, PanelFrame, RuntimeRequest, RuntimeResponse, TaskPoll,
    UiAssets,
};
use wasmtime::{Engine, Instance, Linker, Memory, Module, Store, StoreLimitsBuilder, TypedFunc};

use super::host::{self, HostState};
use super::{FUEL_PER_CALL, WASM_MEMORY_LIMIT};
use crate::call_state::{HostCallState, QueuedCall};
use crate::error::{ExtensionError, wasm_err};
use crate::wire::{check_status, param_wire};

type ProcessFn = TypedFunc<(i32, i32, i32, i32, i32, i64, i32), i32>;

#[allow(dead_code)] // Legacy command/panel exports remain for older packages.
pub(crate) struct ExtensionInstance {
    pub(super) store: Store<HostState>,
    pub(super) memory: Memory,
    pub(super) alloc: TypedFunc<i32, i32>,
    pub(super) free: TypedFunc<(i32, i32), ()>,
    describe: TypedFunc<(i32, i32), i64>,
    create: TypedFunc<(i32, i32), i32>,
    destroy: TypedFunc<i32, ()>,
    prepare: TypedFunc<(i32, i32, i32, i32), i32>,
    set_param: TypedFunc<(i32, i32, i32, i32, f64), i32>,
    process: ProcessFn,
    latency: TypedFunc<i32, i32>,
    draw: TypedFunc<(i32, i32, i32), i64>,
    sub_editor_create: Option<TypedFunc<(i32, i32), i32>>,
    sub_editor_destroy: Option<TypedFunc<i32, ()>>,
    sub_editor_draw: Option<TypedFunc<(i32, i32, i32), i64>>,
    bottom_panel_create: Option<TypedFunc<(i32, i32), i32>>,
    bottom_panel_destroy: Option<TypedFunc<i32, ()>>,
    bottom_panel_draw: Option<TypedFunc<(i32, i32, i32), i64>>,
    command: Option<TypedFunc<(i32, i32, i32, i32), i64>>,
    invoke: Option<TypedFunc<(i32, i32), i64>>,
    task_start: Option<TypedFunc<(i32, i32, i32), i32>>,
    task_poll: Option<TypedFunc<i32, i64>>,
    task_release: Option<TypedFunc<i32, ()>>,
    preload: Option<TypedFunc<(), i32>>,
    load: Option<TypedFunc<(), i32>>,
    unload: Option<TypedFunc<(), i32>>,
    registrations: Option<TypedFunc<(), i64>>,
    update_assets: Option<TypedFunc<(i32, i32), i32>>,
}

#[allow(dead_code)] // Legacy synchronous ABI methods remain for older packages.
impl ExtensionInstance {
    pub(crate) fn instantiate(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<HostCallState>,
    ) -> Result<Self, ExtensionError> {
        let mut instance = Self::create(engine, module, extension_id, calls)?;
        instance.preload_phase()?;
        instance.load_phase()?;
        Ok(instance)
    }

    pub(crate) fn instantiate_preload(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<HostCallState>,
    ) -> Result<Self, ExtensionError> {
        let mut instance = Self::create(engine, module, extension_id, calls)?;
        instance.preload_phase()?;
        Ok(instance)
    }

    fn create(
        engine: &Engine,
        module: &Module,
        extension_id: &str,
        calls: Arc<HostCallState>,
    ) -> Result<Self, ExtensionError> {
        let limits = StoreLimitsBuilder::new()
            .memory_size(WASM_MEMORY_LIMIT)
            .build();
        let mut store = Store::new(
            engine,
            HostState {
                extension_id: extension_id.to_owned(),
                limits,
                calls,
            },
        );
        store.limiter(|state| &mut state.limits);
        store.set_fuel(FUEL_PER_CALL).map_err(wasm_err)?;

        let mut linker = Linker::new(engine);
        host::install(&mut linker)?;
        let instance = linker.instantiate(&mut store, module).map_err(wasm_err)?;
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| ExtensionError::MissingExport("memory".into()))?;

        let abi_version = instance
            .get_typed_func::<(), i32>(&mut store, "notwig_abi_version")
            .map_err(|_| ExtensionError::MissingExport("notwig_abi_version".into()))?;
        let version = abi_version.call(&mut store, ()).map_err(wasm_err)?;
        let expected = i32::try_from(ABI_VERSION)
            .map_err(|_| ExtensionError::Abi("ABI version does not fit in i32".into()))?;
        if version != expected {
            return Err(ExtensionError::Abi(format!(
                "extension ABI {version} does not match host {ABI_VERSION}"
            )));
        }

        let alloc = get_func(&instance, &mut store, "notwig_alloc")?;
        let free = get_func(&instance, &mut store, "notwig_free")?;
        let describe = get_func(&instance, &mut store, "notwig_device_describe")?;
        let create = get_func(&instance, &mut store, "notwig_device_create")?;
        let destroy = get_func(&instance, &mut store, "notwig_device_destroy")?;
        let prepare = get_func(&instance, &mut store, "notwig_device_prepare")?;
        let set_param = get_func(&instance, &mut store, "notwig_device_set_param")?;
        let process = get_func(&instance, &mut store, "notwig_device_process")?;
        let latency = get_func(&instance, &mut store, "notwig_device_latency")?;
        let draw = get_func(&instance, &mut store, "notwig_device_draw")?;
        let sub_editor_create = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "notwig_audio_sub_editor_create")
            .ok();
        let sub_editor_destroy = instance
            .get_typed_func::<i32, ()>(&mut store, "notwig_audio_sub_editor_destroy")
            .ok();
        let sub_editor_draw = instance
            .get_typed_func::<(i32, i32, i32), i64>(&mut store, "notwig_audio_sub_editor_draw")
            .ok();
        let bottom_panel_create = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "notwig_bottom_panel_create")
            .ok();
        let bottom_panel_destroy = instance
            .get_typed_func::<i32, ()>(&mut store, "notwig_bottom_panel_destroy")
            .ok();
        let bottom_panel_draw = instance
            .get_typed_func::<(i32, i32, i32), i64>(&mut store, "notwig_bottom_panel_draw")
            .ok();
        let command = instance
            .get_typed_func::<(i32, i32, i32, i32), i64>(&mut store, "notwig_command_execute")
            .ok();
        let invoke = instance
            .get_typed_func::<(i32, i32), i64>(&mut store, "notwig_ext_invoke")
            .ok();
        let task_start = instance
            .get_typed_func::<(i32, i32, i32), i32>(&mut store, "notwig_task_start")
            .ok();
        let task_poll = instance
            .get_typed_func::<i32, i64>(&mut store, "notwig_task_poll")
            .ok();
        let task_release = instance
            .get_typed_func::<i32, ()>(&mut store, "notwig_task_release")
            .ok();
        let preload = instance
            .get_typed_func::<(), i32>(&mut store, "notwig_ext_preload")
            .ok();
        let load = instance
            .get_typed_func::<(), i32>(&mut store, "notwig_ext_load")
            .ok();
        let unload = instance
            .get_typed_func::<(), i32>(&mut store, "notwig_ext_unload")
            .ok();
        let registrations = instance
            .get_typed_func::<(), i64>(&mut store, "notwig_ext_registrations")
            .ok();
        let update_assets = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "notwig_ext_update_assets")
            .ok();

        let runtime = Self {
            store,
            memory,
            alloc,
            free,
            describe,
            create,
            destroy,
            prepare,
            set_param,
            process,
            latency,
            draw,
            sub_editor_create,
            sub_editor_destroy,
            sub_editor_draw,
            bottom_panel_create,
            bottom_panel_destroy,
            bottom_panel_draw,
            command,
            invoke,
            task_start,
            task_poll,
            task_release,
            preload,
            load,
            unload,
            registrations,
            update_assets,
        };
        Ok(runtime)
    }

    pub(crate) fn preload_phase(&mut self) -> Result<(), ExtensionError> {
        if let Some(preload) = self.preload.clone() {
            self.reset_fuel()?;
            let status = preload.call(&mut self.store, ()).map_err(wasm_err)?;
            check_status(status)?;
        }
        Ok(())
    }

    pub(crate) fn load_phase(&mut self) -> Result<(), ExtensionError> {
        if let Some(load) = self.load.clone() {
            self.reset_fuel()?;
            let status = load.call(&mut self.store, ()).map_err(wasm_err)?;
            check_status(status)?;
        }
        Ok(())
    }

    fn run_unload(&mut self) {
        if let Some(unload) = self.unload.clone() {
            let _ = self.reset_fuel();
            let _ = unload.call(&mut self.store, ());
        }
    }

    pub(crate) fn update_assets(&mut self, assets: &UiAssets) -> Result<(), ExtensionError> {
        let Some(update_assets) = self.update_assets.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_ext_update_assets".into(),
            ));
        };
        let bytes = notwig_ext_api::bitcode::serialize(assets)
            .map_err(|error| ExtensionError::Abi(format!("encode UI assets: {error}")))?;
        let (ptr, len) = self.write_input(&bytes)?;
        self.reset_fuel()?;
        let status = update_assets
            .call(&mut self.store, (ptr, len))
            .map_err(wasm_err);
        self.free_input(ptr, len);
        check_status(status?)
    }

    pub(crate) fn registrations(
        &mut self,
    ) -> Result<Option<ExtensionRegistrations>, ExtensionError> {
        let Some(registrations) = self.registrations.clone() else {
            return Ok(None);
        };
        self.reset_fuel()?;
        let packed = registrations.call(&mut self.store, ()).map_err(wasm_err)?;
        let bytes = self.read_packed_json(packed)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| ExtensionError::Abi(format!("parse registrations: {error}")))
    }

    /// Starts a guest task.
    pub(crate) fn start_task(
        &mut self,
        host_task: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let Some(task_start) = self.task_start.clone() else {
            return Err(ExtensionError::MissingExport("notwig_task_start".into()));
        };
        let host_task = i32::try_from(host_task)
            .map_err(|_| ExtensionError::Abi("host task id does not fit in i32".into()))?;
        let bytes = notwig_ext_api::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode task request: {error}")))?;
        let (ptr, len) = self.write_input(&bytes)?;
        let task = task_start
            .call(&mut self.store, (host_task, ptr, len))
            .map_err(wasm_err);
        self.free_input(ptr, len);
        let task = task?;
        if task < 0 {
            return Err(ExtensionError::Abi("guest task start failed".into()));
        }
        Ok(u64::try_from(task).unwrap_or(0))
    }

    /// Polls a guest task.
    pub(crate) fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        let Some(task_poll) = self.task_poll.clone() else {
            return Err(ExtensionError::MissingExport("notwig_task_poll".into()));
        };
        let task = i32::try_from(task)
            .map_err(|_| ExtensionError::Abi("task id does not fit in i32".into()))?;
        let packed = task_poll.call(&mut self.store, task).map_err(wasm_err)?;
        let bytes = self.read_packed_bytes(packed, MAX_OUTPUT_BYTES)?;
        notwig_ext_api::bitcode::deserialize(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode task poll: {error}")))
    }

    /// Releases a guest task.
    pub(crate) fn release_task(&mut self, task: u64) {
        let Some(task_release) = self.task_release.clone() else {
            return;
        };
        if let Ok(task) = i32::try_from(task) {
            let _ = task_release.call(&mut self.store, task);
        }
    }

    /// Returns the shared host call table.
    pub(crate) fn host_calls(&self) -> Arc<HostCallState> {
        Arc::clone(&self.store.data().calls)
    }

    /// Drains queued guest calls.
    pub(crate) fn take_host_calls(&self) -> Vec<QueuedCall> {
        self.store.data().calls.take_requests()
    }

    /// Completes one queued guest call.
    pub(crate) fn complete_host_call(&self, call: u64, reply: TaskPoll) {
        self.store.data().calls.complete(call, reply);
    }

    fn reset_fuel(&mut self) -> Result<(), ExtensionError> {
        self.store.set_fuel(FUEL_PER_CALL).map_err(wasm_err)
    }

    pub(crate) fn describe(
        &mut self,
        type_id: &str,
    ) -> Result<notwig_core::dsp::DeviceSpec, ExtensionError> {
        let (ptr, len) = self.write_input(type_id.as_bytes())?;
        self.reset_fuel()?;
        let packed = self
            .describe
            .call(&mut self.store, (ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        let json = self.read_packed_json(packed)?;
        serde_json::from_slice(&json)
            .map_err(|error| ExtensionError::Abi(format!("parse device spec: {error}")))
    }

    pub(crate) fn create_device(&mut self, type_id: &str) -> Result<i32, ExtensionError> {
        let (ptr, len) = self.write_input(type_id.as_bytes())?;
        self.reset_fuel()?;
        let handle = self
            .create
            .call(&mut self.store, (ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        Ok(handle)
    }

    pub(crate) fn destroy_device(&mut self, handle: i32) {
        let _ = self.destroy.call(&mut self.store, handle);
    }

    pub(crate) fn prepare_device(
        &mut self,
        handle: i32,
        sample_rate: u32,
        max_block: usize,
        channels: u16,
    ) -> Result<(), ExtensionError> {
        self.reset_fuel()?;
        let sample_rate = i32::try_from(sample_rate)
            .map_err(|_| ExtensionError::Abi("sample rate does not fit in i32".into()))?;
        let max_block = i32::try_from(max_block)
            .map_err(|_| ExtensionError::Abi("block size does not fit in i32".into()))?;
        let status = self
            .prepare
            .call(
                &mut self.store,
                (handle, sample_rate, max_block, i32::from(channels)),
            )
            .map_err(wasm_err)?;
        check_status(status)
    }

    pub(crate) fn set_param(
        &mut self,
        handle: i32,
        param_id: notwig_core::ParamId,
        value: &ParamValue,
    ) -> Result<(), ExtensionError> {
        let id = param_id.to_string();
        let (ptr, len) = self.write_input(id.as_bytes())?;
        let (tag, raw) = param_wire(value);
        self.reset_fuel()?;
        let status = self
            .set_param
            .call(&mut self.store, (handle, ptr, len, tag, raw))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        check_status(status)
    }

    pub(crate) fn process(
        &mut self,
        handle: i32,
        audio_ptr: i32,
        frames: usize,
        events_ptr: i32,
        event_count: usize,
        sample_position: u64,
        playing: bool,
    ) -> Result<i32, ExtensionError> {
        self.reset_fuel()?;
        let frames = i32::try_from(frames)
            .map_err(|_| ExtensionError::Abi("frame count does not fit in i32".into()))?;
        let event_count = i32::try_from(event_count)
            .map_err(|_| ExtensionError::Abi("event count does not fit in i32".into()))?;
        let sample_position = i64::try_from(sample_position)
            .map_err(|_| ExtensionError::Abi("sample position does not fit in i64".into()))?;
        self.process
            .call(
                &mut self.store,
                (
                    handle,
                    audio_ptr,
                    frames,
                    events_ptr,
                    event_count,
                    sample_position,
                    i32::from(playing),
                ),
            )
            .map_err(wasm_err)
    }

    pub(crate) fn latency(&mut self, handle: i32) -> u32 {
        let _ = self.reset_fuel();
        self.latency
            .call(&mut self.store, handle)
            .ok()
            .and_then(|samples| u32::try_from(samples).ok())
            .unwrap_or(0)
    }

    pub(crate) fn invoke(
        &mut self,
        request: &RuntimeRequest,
    ) -> Result<RuntimeResponse, ExtensionError> {
        let Some(invoke) = self.invoke.clone() else {
            return Err(ExtensionError::MissingExport("notwig_ext_invoke".into()));
        };
        let payload = notwig_ext_api::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode invoke request: {error}")))?;
        let (ptr, len) = self.write_input(&payload)?;
        self.reset_fuel()?;
        let packed = invoke.call(&mut self.store, (ptr, len)).map_err(wasm_err);
        self.free_input(ptr, len);
        let bytes = self.read_packed_bytes(packed?, MAX_OUTPUT_BYTES)?;
        notwig_ext_api::bitcode::deserialize::<RuntimeResponse>(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode invoke response: {error}")))
    }

    pub(crate) fn execute_command(
        &mut self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        let Some(command) = self.command.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_command_execute".into(),
            ));
        };
        let context = postcard::to_allocvec(context)
            .map_err(|error| ExtensionError::Abi(format!("encode command context: {error}")))?;
        let (command_ptr, command_len) = self.write_input(id.as_bytes())?;
        let (context_ptr, context_len) = match self.write_input(&context) {
            Ok(values) => values,
            Err(error) => {
                self.free_input(command_ptr, command_len);
                return Err(error);
            }
        };
        self.reset_fuel()?;
        let packed = command
            .call(
                &mut self.store,
                (command_ptr, command_len, context_ptr, context_len),
            )
            .map_err(wasm_err);
        self.free_input(context_ptr, context_len);
        self.free_input(command_ptr, command_len);
        let packed = packed?;
        let bytes = self.read_packed_bytes(packed, MAX_OUTPUT_BYTES)?;
        let effect: CommandEffect = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode command effect: {error}")))?;
        if let CommandEffect::Apply { edits, .. } = &effect
            && edits.len() > MAX_COMMAND_EDITS
        {
            return Err(ExtensionError::Abi(
                "command returned too many edits".into(),
            ));
        }
        Ok(effect)
    }

    pub(crate) fn create_audio_sub_editor(
        &mut self,
        renderer: &str,
    ) -> Result<i32, ExtensionError> {
        let Some(create) = self.sub_editor_create.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_audio_sub_editor_create".into(),
            ));
        };
        let (ptr, len) = self.write_input(renderer.as_bytes())?;
        self.reset_fuel()?;
        let handle = create.call(&mut self.store, (ptr, len)).map_err(wasm_err)?;
        self.free_input(ptr, len);
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        Ok(handle)
    }

    pub(crate) fn destroy_audio_sub_editor(&mut self, handle: i32) {
        if let Some(destroy) = self.sub_editor_destroy.clone() {
            let _ = self.reset_fuel();
            let _ = destroy.call(&mut self.store, handle);
        }
    }

    pub(crate) fn draw_audio_sub_editor(
        &mut self,
        handle: i32,
        context: &AudioSubEditorContext,
    ) -> Result<AudioSubEditorFrame, ExtensionError> {
        let Some(draw) = self.sub_editor_draw.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_audio_sub_editor_draw".into(),
            ));
        };
        let context = postcard::to_allocvec(context)
            .map_err(|error| ExtensionError::Abi(format!("encode sub-editor context: {error}")))?;
        let (ptr, len) = self.write_input(&context)?;
        self.reset_fuel()?;
        let packed = draw
            .call(&mut self.store, (handle, ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        let bytes = self.read_packed_bytes(packed, MAX_PANEL_FRAME_BYTES)?;
        let frame: AudioSubEditorFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode sub-editor frame: {error}")))?;
        frame.validate().map_err(ExtensionError::Abi)?;
        Ok(frame)
    }

    pub(crate) fn create_bottom_panel(&mut self, panel_id: &str) -> Result<i32, ExtensionError> {
        let Some(create) = self.bottom_panel_create.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_bottom_panel_create".into(),
            ));
        };
        let (ptr, len) = self.write_input(panel_id.as_bytes())?;
        self.reset_fuel()?;
        let handle = create.call(&mut self.store, (ptr, len)).map_err(wasm_err)?;
        self.free_input(ptr, len);
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        Ok(handle)
    }

    pub(crate) fn destroy_bottom_panel(&mut self, handle: i32) {
        if let Some(destroy) = self.bottom_panel_destroy.clone() {
            let _ = self.reset_fuel();
            let _ = destroy.call(&mut self.store, handle);
        }
    }

    pub(crate) fn draw_bottom_panel(
        &mut self,
        handle: i32,
        context: &BottomPanelContext,
    ) -> Result<BottomPanelFrame, ExtensionError> {
        let Some(draw) = self.bottom_panel_draw.clone() else {
            return Err(ExtensionError::MissingExport(
                "notwig_bottom_panel_draw".into(),
            ));
        };
        let context = postcard::to_allocvec(context).map_err(|error| {
            ExtensionError::Abi(format!("encode bottom panel context: {error}"))
        })?;
        let (ptr, len) = self.write_input(&context)?;
        self.reset_fuel()?;
        let packed = draw
            .call(&mut self.store, (handle, ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        let bytes = self.read_packed_bytes(packed, MAX_PANEL_FRAME_BYTES)?;
        let frame: BottomPanelFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode bottom panel frame: {error}")))?;
        frame.validate().map_err(ExtensionError::Abi)?;
        Ok(frame)
    }

    pub(crate) fn draw_panel(
        &mut self,
        handle: i32,
        context: &DeviceDrawContext,
    ) -> Result<PanelFrame, ExtensionError> {
        let context = postcard::to_allocvec(context)
            .map_err(|error| ExtensionError::Abi(format!("encode egui context: {error}")))?;
        let (ptr, len) = self.write_input(&context)?;
        self.reset_fuel()?;
        let packed = self
            .draw
            .call(&mut self.store, (handle, ptr, len))
            .map_err(wasm_err)?;
        self.free_input(ptr, len);
        let bytes = self.read_packed_bytes(packed, MAX_PANEL_FRAME_BYTES)?;
        let frame: PanelFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode egui frame: {error}")))?;
        frame
            .validate()
            .map_err(|error| ExtensionError::Abi(format!("invalid egui frame: {error}")))?;
        Ok(frame)
    }
}

impl Drop for ExtensionInstance {
    fn drop(&mut self) {
        self.run_unload();
    }
}

fn get_func<Params, Results>(
    instance: &Instance,
    store: &mut Store<HostState>,
    name: &str,
) -> Result<TypedFunc<Params, Results>, ExtensionError>
where
    Params: wasmtime::WasmParams,
    Results: wasmtime::WasmResults,
{
    instance
        .get_typed_func::<Params, Results>(store, name)
        .map_err(|_| ExtensionError::MissingExport(name.to_owned()))
}
