#![allow(unsafe_code)]

use std::ffi::c_void;
use std::path::Path;
use std::sync::Arc;

use libloading::Library;
use notwig_core::ParamValue;
use notwig_ext_api::{
    ABI_VERSION, AudioSubEditorContext, AudioSubEditorFrame, BottomPanelContext, BottomPanelFrame,
    CommandContext, CommandEffect, DeviceDrawContext, ExtensionRegistrations, HostApi,
    HostCallRequest, MAX_COMMAND_EDITS, MAX_OUTPUT_BYTES, MAX_PANEL_FRAME_BYTES, PanelFrame,
    RemoteTarget, TaskPoll, UiAssets,
};

use crate::call_state::{HostCallState, QueuedCall};
use crate::error::ExtensionError;
use crate::wire::{check_status_with, param_wire};

/// Matches `NotwigNativeBytes` in the generated native extension ABI.
#[repr(C)]
#[derive(Clone, Copy)]
struct NativeBytes {
    ptr: *const u8,
    len: usize,
}

type AbiVersionFn = unsafe extern "C" fn() -> i32;
type DescribeFn = unsafe extern "C" fn(*const u8, usize) -> NativeBytes;
type CreateFn = unsafe extern "C" fn(*const u8, usize) -> i32;
type DestroyFn = unsafe extern "C" fn(i32);
type PrepareFn = unsafe extern "C" fn(i32, i32, i32, i32) -> i32;
type SetParamFn = unsafe extern "C" fn(i32, *const u8, usize, i32, f64) -> i32;
type ProcessFn = unsafe extern "C" fn(i32, *mut f32, i32, *const u8, i32, i64, i32) -> i32;
type LatencyFn = unsafe extern "C" fn(i32) -> i32;
type DrawFn = unsafe extern "C" fn(i32, *const u8, usize) -> NativeBytes;
type SubEditorCreateFn = unsafe extern "C" fn(*const u8, usize) -> i32;
type SubEditorDestroyFn = unsafe extern "C" fn(i32);
type SubEditorDrawFn = unsafe extern "C" fn(i32, *const u8, usize) -> NativeBytes;
type CommandFn = unsafe extern "C" fn(*const u8, usize, *const u8, usize) -> NativeBytes;
type InvokeFn = unsafe extern "C" fn(*const u8, usize) -> NativeBytes;
type PhaseFn = unsafe extern "C" fn() -> i32;
type RegistrationsFn = unsafe extern "C" fn() -> NativeBytes;
type TaskStartFn = unsafe extern "C" fn(u64, *const u8, usize) -> i32;
type TaskPollFn = unsafe extern "C" fn(u64) -> NativeBytes;
type TaskReleaseFn = unsafe extern "C" fn(u64);
type HostInstallFn = unsafe extern "C" fn(*const HostApi) -> i32;
type UpdateAssetsFn = unsafe extern "C" fn(*const u8, usize) -> i32;

/// A loaded native extension shared library.
#[allow(dead_code)] // Legacy command/panel exports remain for older packages.
pub(crate) struct NativeLibrary {
    _library: Library,
    describe: DescribeFn,
    create: CreateFn,
    destroy: DestroyFn,
    prepare: PrepareFn,
    set_param: SetParamFn,
    process: ProcessFn,
    latency: LatencyFn,
    draw: DrawFn,
    sub_editor_create: Option<SubEditorCreateFn>,
    sub_editor_destroy: Option<SubEditorDestroyFn>,
    sub_editor_draw: Option<SubEditorDrawFn>,
    bottom_panel_create: Option<SubEditorCreateFn>,
    bottom_panel_destroy: Option<SubEditorDestroyFn>,
    bottom_panel_draw: Option<SubEditorDrawFn>,
    command: Option<CommandFn>,
    invoke: Option<InvokeFn>,
    preload: Option<PhaseFn>,
    load: Option<PhaseFn>,
    unload: Option<PhaseFn>,
    registrations: Option<RegistrationsFn>,
    task_start: Option<TaskStartFn>,
    task_poll: Option<TaskPollFn>,
    task_release: Option<TaskReleaseFn>,
    update_assets: Option<UpdateAssetsFn>,
    host_install: Option<HostInstallFn>,
    calls: Arc<HostCallState>,
}

impl NativeLibrary {
    pub(crate) fn load(
        path: &Path,
        calls: Arc<HostCallState>,
    ) -> Result<Arc<Self>, ExtensionError> {
        let library = unsafe { Library::new(path) }
            .map_err(|error| ExtensionError::Native(format!("load {}: {error}", path.display())))?;
        unsafe {
            let version: AbiVersionFn = *library
                .get(b"notwig_abi_version\0")
                .map_err(|error| missing_export("notwig_abi_version", error))?;
            let expected = i32::try_from(ABI_VERSION)
                .map_err(|_| ExtensionError::Abi("ABI version does not fit in i32".into()))?;
            let found = version();
            if found != expected {
                return Err(ExtensionError::Abi(format!(
                    "extension ABI {found} does not match host {ABI_VERSION}"
                )));
            }
            let loaded = Arc::new(Self {
                describe: *library
                    .get(b"notwig_device_describe\0")
                    .map_err(|error| missing_export("notwig_device_describe", error))?,
                create: *library
                    .get(b"notwig_device_create\0")
                    .map_err(|error| missing_export("notwig_device_create", error))?,
                destroy: *library
                    .get(b"notwig_device_destroy\0")
                    .map_err(|error| missing_export("notwig_device_destroy", error))?,
                prepare: *library
                    .get(b"notwig_device_prepare\0")
                    .map_err(|error| missing_export("notwig_device_prepare", error))?,
                set_param: *library
                    .get(b"notwig_device_set_param\0")
                    .map_err(|error| missing_export("notwig_device_set_param", error))?,
                process: *library
                    .get(b"notwig_device_process\0")
                    .map_err(|error| missing_export("notwig_device_process", error))?,
                latency: *library
                    .get(b"notwig_device_latency\0")
                    .map_err(|error| missing_export("notwig_device_latency", error))?,
                draw: *library
                    .get(b"notwig_device_draw\0")
                    .map_err(|error| missing_export("notwig_device_draw", error))?,
                sub_editor_create: library
                    .get::<SubEditorCreateFn>(b"notwig_audio_sub_editor_create\0")
                    .ok()
                    .map(|function| *function),
                sub_editor_destroy: library
                    .get::<SubEditorDestroyFn>(b"notwig_audio_sub_editor_destroy\0")
                    .ok()
                    .map(|function| *function),
                sub_editor_draw: library
                    .get::<SubEditorDrawFn>(b"notwig_audio_sub_editor_draw\0")
                    .ok()
                    .map(|function| *function),
                bottom_panel_create: library
                    .get::<SubEditorCreateFn>(b"notwig_bottom_panel_create\0")
                    .ok()
                    .map(|function| *function),
                bottom_panel_destroy: library
                    .get::<SubEditorDestroyFn>(b"notwig_bottom_panel_destroy\0")
                    .ok()
                    .map(|function| *function),
                bottom_panel_draw: library
                    .get::<SubEditorDrawFn>(b"notwig_bottom_panel_draw\0")
                    .ok()
                    .map(|function| *function),
                command: library
                    .get::<CommandFn>(b"notwig_command_execute\0")
                    .ok()
                    .map(|command| *command),
                invoke: library
                    .get::<InvokeFn>(b"notwig_ext_invoke\0")
                    .ok()
                    .map(|invoke| *invoke),
                preload: library
                    .get::<PhaseFn>(b"notwig_ext_preload\0")
                    .ok()
                    .map(|function| *function),
                load: library
                    .get::<PhaseFn>(b"notwig_ext_load\0")
                    .ok()
                    .map(|function| *function),
                unload: library
                    .get::<PhaseFn>(b"notwig_ext_unload\0")
                    .ok()
                    .map(|function| *function),
                registrations: library
                    .get::<RegistrationsFn>(b"notwig_ext_registrations\0")
                    .ok()
                    .map(|function| *function),
                task_start: library
                    .get::<TaskStartFn>(b"notwig_task_start\0")
                    .ok()
                    .map(|function| *function),
                task_poll: library
                    .get::<TaskPollFn>(b"notwig_task_poll\0")
                    .ok()
                    .map(|function| *function),
                task_release: library
                    .get::<TaskReleaseFn>(b"notwig_task_release\0")
                    .ok()
                    .map(|function| *function),
                update_assets: library
                    .get::<UpdateAssetsFn>(b"notwig_ext_update_assets\0")
                    .ok()
                    .map(|function| *function),
                host_install: library
                    .get::<HostInstallFn>(b"notwig_host_install\0")
                    .ok()
                    .map(|function| *function),
                calls: Arc::clone(&calls),
                _library: library,
            });
            if let Some(install) = loaded.host_install {
                let api = HostApi {
                    context: Arc::as_ptr(&calls).cast::<c_void>(),
                    call_start: native_call_start,
                    call_poll: native_call_poll,
                    targets: native_targets,
                };
                if install(&raw const api) != 0 {
                    return Err(ExtensionError::Abi("native host API install failed".into()));
                }
            }
            Ok(loaded)
        }
    }

    pub(crate) fn preload(&self) -> Result<(), ExtensionError> {
        if let Some(preload) = self.preload {
            check_status(unsafe { preload() })?;
        }
        Ok(())
    }

    pub(crate) fn load_phase(&self) -> Result<(), ExtensionError> {
        if let Some(load) = self.load {
            check_status(unsafe { load() })?;
        }
        Ok(())
    }

    pub(crate) fn update_assets(&self, assets: &UiAssets) -> Result<(), ExtensionError> {
        let Some(update_assets) = self.update_assets else {
            return Err(ExtensionError::MissingExport(
                "notwig_ext_update_assets".into(),
            ));
        };
        let bytes = notwig_ext_api::bitcode::serialize(assets)
            .map_err(|error| ExtensionError::Abi(format!("encode UI assets: {error}")))?;
        let status = unsafe { update_assets(bytes.as_ptr(), bytes.len()) };
        check_status(status)
    }

    pub(crate) fn registrations(&self) -> Result<Option<ExtensionRegistrations>, ExtensionError> {
        let Some(registrations) = self.registrations else {
            return Ok(None);
        };
        let bytes = read_bytes_with_limit(unsafe { registrations() }, MAX_OUTPUT_BYTES)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| ExtensionError::Abi(format!("parse registrations: {error}")))
    }
}

impl Drop for NativeLibrary {
    fn drop(&mut self) {
        if let Some(unload) = self.unload {
            unsafe {
                let _ = unload();
            }
        }
    }
}

fn missing_export(name: &str, error: impl std::fmt::Display) -> ExtensionError {
    ExtensionError::MissingExport(format!("{name}: {error}"))
}

/// A native device instance created from a loaded library.
pub(crate) struct NativeInstance {
    library: Arc<NativeLibrary>,
    handle: i32,
}

impl Drop for NativeInstance {
    fn drop(&mut self) {
        if self.handle != 0 {
            unsafe {
                (self.library.destroy)(self.handle);
            }
        }
    }
}

#[allow(dead_code)] // Legacy synchronous ABI methods remain for older packages.
impl NativeInstance {
    pub(crate) fn new(library: Arc<NativeLibrary>) -> Self {
        Self { library, handle: 0 }
    }

    pub(crate) fn describe(
        &mut self,
        type_id: &str,
    ) -> Result<notwig_core::dsp::DeviceSpec, ExtensionError> {
        let bytes = unsafe { (self.library.describe)(type_id.as_ptr(), type_id.len()) };
        let json = read_bytes(bytes)?;
        serde_json::from_slice(&json)
            .map_err(|error| ExtensionError::Abi(format!("parse device spec: {error}")))
    }

    pub(crate) fn create_device(&mut self, type_id: &str) -> Result<i32, ExtensionError> {
        let handle = unsafe { (self.library.create)(type_id.as_ptr(), type_id.len()) };
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        self.handle = handle;
        Ok(handle)
    }

    pub(crate) fn prepare_device(
        &mut self,
        handle: i32,
        sample_rate: u32,
        max_block: usize,
        channels: u16,
    ) -> Result<(), ExtensionError> {
        let sample_rate = i32::try_from(sample_rate)
            .map_err(|_| ExtensionError::Abi("sample rate does not fit in i32".into()))?;
        let max_block = i32::try_from(max_block)
            .map_err(|_| ExtensionError::Abi("block size does not fit in i32".into()))?;
        let status =
            unsafe { (self.library.prepare)(handle, sample_rate, max_block, i32::from(channels)) };
        check_status(status)
    }

    pub(crate) fn set_param(
        &mut self,
        handle: i32,
        param_id: notwig_core::ParamId,
        value: &ParamValue,
    ) -> Result<(), ExtensionError> {
        let id = param_id.to_string();
        let (tag, raw) = param_wire(value);
        let status = unsafe { (self.library.set_param)(handle, id.as_ptr(), id.len(), tag, raw) };
        check_status(status)
    }

    pub(crate) fn process(
        &mut self,
        handle: i32,
        audio_ptr: *mut f32,
        frames: usize,
        events_ptr: *const u8,
        event_count: usize,
        sample_position: u64,
        playing: bool,
    ) -> Result<i32, ExtensionError> {
        let frames = i32::try_from(frames)
            .map_err(|_| ExtensionError::Abi("frame count does not fit in i32".into()))?;
        let event_count = i32::try_from(event_count)
            .map_err(|_| ExtensionError::Abi("event count does not fit in i32".into()))?;
        let sample_position = i64::try_from(sample_position)
            .map_err(|_| ExtensionError::Abi("sample position does not fit in i64".into()))?;
        Ok(unsafe {
            (self.library.process)(
                handle,
                audio_ptr,
                frames,
                events_ptr,
                event_count,
                sample_position,
                i32::from(playing),
            )
        })
    }

    pub(crate) fn latency(&mut self, handle: i32) -> u32 {
        let samples = unsafe { (self.library.latency)(handle) };
        u32::try_from(samples).unwrap_or(0)
    }

    pub(crate) fn update_assets(&mut self, assets: &UiAssets) -> Result<(), ExtensionError> {
        self.library.update_assets(assets)
    }

    pub(crate) fn registrations(
        &mut self,
    ) -> Result<Option<ExtensionRegistrations>, ExtensionError> {
        self.library.registrations()
    }

    pub(crate) fn create_bottom_panel(&mut self, panel_id: &str) -> Result<i32, ExtensionError> {
        let Some(create) = self.library.bottom_panel_create else {
            return Err(ExtensionError::MissingExport(
                "notwig_bottom_panel_create".into(),
            ));
        };
        let handle = unsafe { create(panel_id.as_ptr(), panel_id.len()) };
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        Ok(handle)
    }

    pub(crate) fn destroy_bottom_panel(&mut self, handle: i32) {
        if let Some(destroy) = self.library.bottom_panel_destroy {
            unsafe {
                destroy(handle);
            }
        }
    }

    pub(crate) fn draw_bottom_panel(
        &mut self,
        handle: i32,
        context: &BottomPanelContext,
    ) -> Result<BottomPanelFrame, ExtensionError> {
        let Some(draw) = self.library.bottom_panel_draw else {
            return Err(ExtensionError::MissingExport(
                "notwig_bottom_panel_draw".into(),
            ));
        };
        let context = postcard::to_allocvec(context).map_err(|error| {
            ExtensionError::Abi(format!("encode bottom panel context: {error}"))
        })?;
        let bytes = unsafe { draw(handle, context.as_ptr(), context.len()) };
        let bytes = read_bytes(bytes)?;
        let frame: BottomPanelFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode bottom panel frame: {error}")))?;
        frame.validate().map_err(ExtensionError::Abi)?;
        Ok(frame)
    }

    pub(crate) fn invoke(
        &mut self,
        request: &notwig_ext_api::RuntimeRequest,
    ) -> Result<notwig_ext_api::RuntimeResponse, ExtensionError> {
        let Some(invoke) = self.library.invoke else {
            return Err(ExtensionError::MissingExport("notwig_ext_invoke".into()));
        };
        let payload = notwig_ext_api::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode invoke request: {error}")))?;
        let bytes = unsafe { invoke(payload.as_ptr(), payload.len()) };
        let bytes = read_bytes(bytes)?;
        notwig_ext_api::bitcode::deserialize::<notwig_ext_api::RuntimeResponse>(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode invoke response: {error}")))
    }

    pub(crate) fn start_task(
        &mut self,
        host_task: u64,
        request: &notwig_ext_api::RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let Some(task_start) = self.library.task_start else {
            return Err(ExtensionError::MissingExport("notwig_task_start".into()));
        };
        let bytes = notwig_ext_api::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode task request: {error}")))?;
        let task = unsafe { task_start(host_task, bytes.as_ptr(), bytes.len()) };
        if task < 0 {
            return Err(ExtensionError::Abi("native task start failed".into()));
        }
        Ok(u64::try_from(task).unwrap_or(0))
    }

    pub(crate) fn poll_task(&mut self, task: u64) -> Result<TaskPoll, ExtensionError> {
        let Some(task_poll) = self.library.task_poll else {
            return Err(ExtensionError::MissingExport("notwig_task_poll".into()));
        };
        let bytes = unsafe { task_poll(task) };
        let bytes = read_bytes(bytes)?;
        notwig_ext_api::bitcode::deserialize(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode task poll: {error}")))
    }

    pub(crate) fn release_task(&mut self, task: u64) {
        if let Some(task_release) = self.library.task_release {
            unsafe { task_release(task) };
        }
    }

    pub(crate) fn host_calls(&self) -> Arc<HostCallState> {
        Arc::clone(&self.library.calls)
    }

    pub(crate) fn take_host_calls(&self) -> Vec<QueuedCall> {
        self.library.calls.take_requests()
    }

    pub(crate) fn complete_host_call(&self, call: u64, reply: TaskPoll) {
        self.library.calls.complete(call, reply);
    }

    pub(crate) fn execute_command(
        &mut self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, ExtensionError> {
        let Some(command) = self.library.command else {
            return Err(ExtensionError::MissingExport(
                "notwig_command_execute".into(),
            ));
        };
        let context = postcard::to_allocvec(context)
            .map_err(|error| ExtensionError::Abi(format!("encode command context: {error}")))?;
        let bytes = unsafe { command(id.as_ptr(), id.len(), context.as_ptr(), context.len()) };
        let bytes = read_bytes(bytes)?;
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
        let Some(create) = self.library.sub_editor_create else {
            return Err(ExtensionError::MissingExport(
                "notwig_audio_sub_editor_create".into(),
            ));
        };
        let handle = unsafe { create(renderer.as_ptr(), renderer.len()) };
        if handle < 0 {
            return Err(ExtensionError::InvalidHandle);
        }
        Ok(handle)
    }

    pub(crate) fn destroy_audio_sub_editor(&mut self, handle: i32) {
        if let Some(destroy) = self.library.sub_editor_destroy {
            unsafe {
                destroy(handle);
            }
        }
    }

    pub(crate) fn draw_audio_sub_editor(
        &mut self,
        handle: i32,
        context: &AudioSubEditorContext,
    ) -> Result<AudioSubEditorFrame, ExtensionError> {
        let Some(draw) = self.library.sub_editor_draw else {
            return Err(ExtensionError::MissingExport(
                "notwig_audio_sub_editor_draw".into(),
            ));
        };
        let context = postcard::to_allocvec(context)
            .map_err(|error| ExtensionError::Abi(format!("encode sub-editor context: {error}")))?;
        let bytes = unsafe { draw(handle, context.as_ptr(), context.len()) };
        let bytes = read_bytes_with_limit(bytes, MAX_PANEL_FRAME_BYTES)?;
        let frame: AudioSubEditorFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode sub-editor frame: {error}")))?;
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
        let bytes = unsafe { (self.library.draw)(handle, context.as_ptr(), context.len()) };
        let bytes = read_bytes_with_limit(bytes, MAX_PANEL_FRAME_BYTES)?;
        let frame: PanelFrame = postcard::from_bytes(&bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode egui frame: {error}")))?;
        frame
            .validate()
            .map_err(|error| ExtensionError::Abi(format!("invalid egui frame: {error}")))?;
        Ok(frame)
    }
}

unsafe extern "C" fn native_call_start(
    context: *const c_void,
    caller: u64,
    ptr: *const u8,
    len: usize,
) -> u64 {
    if context.is_null() || (ptr.is_null() && len != 0) {
        return 0;
    }
    let state = unsafe { &*context.cast::<HostCallState>() };
    let bytes = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let Ok(request) = notwig_ext_api::bitcode::deserialize::<HostCallRequest>(bytes) else {
        return 0;
    };
    state.start(caller, request)
}

unsafe extern "C" fn native_call_poll(
    context: *const c_void,
    call: u64,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if context.is_null() || out_ptr.is_null() {
        return -1;
    }
    let state = unsafe { &*context.cast::<HostCallState>() };
    let poll = state.poll(call);
    let Ok(bytes) = notwig_ext_api::bitcode::serialize(&poll) else {
        return -1;
    };
    if bytes.len() > out_cap {
        return -2;
    }
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, bytes.len()) };
    i32::try_from(bytes.len()).unwrap_or(-2)
}

unsafe extern "C" fn native_targets(
    context: *const c_void,
    point_ptr: *const u8,
    point_len: usize,
    trait_hash: u64,
    abi_version: u32,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if context.is_null() || out_ptr.is_null() || (point_ptr.is_null() && point_len != 0) {
        return -1;
    }
    let state = unsafe { &*context.cast::<HostCallState>() };
    let point = if point_len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(point_ptr, point_len) }
    };
    let Ok(point) = std::str::from_utf8(point) else {
        return -1;
    };
    let targets: Vec<RemoteTarget> = state.targets(point, trait_hash, abi_version);
    let Ok(bytes) = notwig_ext_api::bitcode::serialize(&targets) else {
        return -1;
    };
    if bytes.len() > out_cap {
        return -2;
    }
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, bytes.len()) };
    i32::try_from(bytes.len()).unwrap_or(-2)
}

fn read_bytes(bytes: NativeBytes) -> Result<Vec<u8>, ExtensionError> {
    read_bytes_with_limit(bytes, MAX_OUTPUT_BYTES)
}

fn read_bytes_with_limit(bytes: NativeBytes, max: usize) -> Result<Vec<u8>, ExtensionError> {
    if bytes.ptr.is_null() || bytes.len == 0 {
        return Err(ExtensionError::Abi("empty result".into()));
    }
    if bytes.len > max {
        return Err(ExtensionError::Abi("result is too large".into()));
    }
    let data = unsafe { std::slice::from_raw_parts(bytes.ptr, bytes.len) };
    Ok(data.to_vec())
}

fn check_status(status: i32) -> Result<(), ExtensionError> {
    check_status_with(status, ExtensionError::Native)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notwig_ext_api::{HostCallRequest, RemoteTarget, TaskPoll};

    fn request() -> HostCallRequest {
        HostCallRequest {
            target: RemoteTarget::new("impl", 1),
            trait_hash: 1,
            abi_version: 2,
            method: "run".to_owned(),
            payload: Vec::new(),
        }
    }

    #[test]
    fn native_host_call_api_round_trips() {
        let state = HostCallState::default();
        let context = (&raw const state).cast::<c_void>();
        let bytes = notwig_ext_api::bitcode::serialize(&request()).expect("encode request");
        let call = unsafe { native_call_start(context, 7, bytes.as_ptr(), bytes.len()) };
        assert_ne!(call, 0);
        assert_eq!(state.take_requests().len(), 1);

        state.complete(call, TaskPoll::Ready(b"ok".to_vec()));
        let mut out = vec![0_u8; 1024];
        let len = unsafe { native_call_poll(context, call, out.as_mut_ptr(), out.len()) };
        assert!(len > 0);
        out.truncate(usize::try_from(len).expect("length"));
        let poll: TaskPoll = notwig_ext_api::bitcode::deserialize(&out).expect("decode poll");
        assert_eq!(poll, TaskPoll::Ready(b"ok".to_vec()));

        state.set_targets("point", 1, 2, vec![RemoteTarget::new("impl", 1)]);
        let point = b"point";
        let mut out = vec![0_u8; 1024];
        let len = unsafe {
            native_targets(
                context,
                point.as_ptr(),
                point.len(),
                1,
                2,
                out.as_mut_ptr(),
                out.len(),
            )
        };
        assert!(len > 0);
        out.truncate(usize::try_from(len).expect("length"));
        let targets: Vec<RemoteTarget> =
            notwig_ext_api::bitcode::deserialize(&out).expect("decode targets");
        assert_eq!(targets.len(), 1);
    }
}
