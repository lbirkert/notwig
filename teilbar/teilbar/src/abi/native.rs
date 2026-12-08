#![allow(unsafe_code)]
#![allow(dead_code)]
//! Native shared-object extension instance.
//!
//! The guest exports a C-shaped ABI: pointer/length buffers for JSON and
//! bitcode, plus a function table installed through `teilbar_runtime_install`.

use std::ffi::c_void;
use std::path::Path;
use std::slice;
use std::sync::Arc;

use libloading::{Library, Symbol};
use teilbar_ext::{
    ABI_VERSION, PackRegistrations, RuntimeApi, RuntimeCallRequest, RuntimeRequest, TaskPoll,
};

use crate::call_state::RuntimeCallState;
use crate::error::ExtensionError;
use crate::wire::check_status;

#[repr(C)]
struct NativeBytes {
    ptr: *const u8,
    len: usize,
}

pub(crate) struct NativeInstance {
    library: Library,
    calls: Arc<RuntimeCallState>,
}

impl NativeInstance {
    pub(crate) fn load(path: &Path, calls: Arc<RuntimeCallState>) -> Result<Self, ExtensionError> {
        let library = unsafe { Library::new(path) }
            .map_err(|error| ExtensionError::Native(error.to_string()))?;
        let instance = Self { library, calls };
        let version = instance.call::<i32, ()>(b"teilbar_abi_version", ())?;
        if version != i32::try_from(ABI_VERSION).unwrap_or(-1) {
            return Err(ExtensionError::Abi(format!(
                "extension ABI {version} does not match host {ABI_VERSION}"
            )));
        }
        let preload = instance.call::<i32, ()>(b"teilbar_ext_preload", ())?;
        if preload != 0 {
            return Err(ExtensionError::Abi("native preload failed".into()));
        }
        let load = instance.call::<i32, ()>(b"teilbar_ext_load", ())?;
        if load != 0 {
            return Err(ExtensionError::Abi("native load failed".into()));
        }
        instance.install_api()?;
        Ok(instance)
    }

    fn install_api(&self) -> Result<(), ExtensionError> {
        let api = RuntimeApi {
            context: Arc::as_ptr(&self.calls).cast::<c_void>(),
            call_start,
            call_poll,
            targets,
        };
        let install: Symbol<unsafe extern "C" fn(*const RuntimeApi) -> i32> = unsafe {
            self.library
                .get(b"teilbar_runtime_install")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let status = unsafe { install(std::ptr::from_ref(&api)) };
        if status != 0 {
            return Err(ExtensionError::Abi("native runtime install failed".into()));
        }
        Ok(())
    }

    fn call<R, A>(&self, name: &[u8], args: A) -> Result<R, ExtensionError> {
        let function: Symbol<extern "C" fn(A) -> R> = unsafe {
            self.library
                .get(name)
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        Ok(function(args))
    }

    pub(crate) fn registrations(&self) -> Result<Option<PackRegistrations>, ExtensionError> {
        let bytes = self.bytes(b"teilbar_ext_registrations")?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| ExtensionError::Abi(format!("parse registrations: {error}")))
    }

    pub(crate) fn update_assets(&self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let function: Symbol<extern "C" fn(*const u8, usize) -> i32> = unsafe {
            self.library
                .get(b"teilbar_ext_update_assets")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let status = function(bytes.as_ptr(), bytes.len());
        if status != 0 {
            return Err(ExtensionError::Abi("native asset update failed".into()));
        }
        Ok(())
    }

    pub(crate) fn start_task(
        &self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let bytes = teilbar_ext::bitcode::serialize(request)
            .map_err(|error| ExtensionError::Abi(format!("encode task request: {error}")))?;
        let function: Symbol<extern "C" fn(u64, *const u8, usize) -> i32> = unsafe {
            self.library
                .get(b"teilbar_task_start")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let task = function(task_id, bytes.as_ptr(), bytes.len());
        if task < 0 {
            return Err(ExtensionError::Abi("native task start failed".into()));
        }
        Ok(u64::try_from(task).unwrap_or(0))
    }

    pub(crate) fn poll_task(&self, task: u64) -> Result<TaskPoll, ExtensionError> {
        let function: Symbol<extern "C" fn(u64) -> NativeBytes> = unsafe {
            self.library
                .get(b"teilbar_task_poll")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let packed = function(task);
        let bytes = unsafe { slice::from_raw_parts(packed.ptr, packed.len) };
        teilbar_ext::bitcode::deserialize(bytes)
            .map_err(|error| ExtensionError::Abi(format!("decode task poll: {error}")))
    }

    pub(crate) fn release_task(&self, task: u64) {
        if let Ok(function) = unsafe {
            self.library
                .get::<extern "C" fn(u64)>(b"teilbar_task_release")
        } {
            function(task);
        }
    }

    pub(crate) fn device_types(&self) -> Result<Vec<String>, ExtensionError> {
        let Ok(function) = (unsafe {
            self.library
                .get::<extern "C" fn(*mut u8, usize) -> isize>(b"teilbar_device_types")
        }) else {
            return Ok(Vec::new());
        };
        let mut out = vec![0_u8; 64 * 1024];
        let len = function(out.as_mut_ptr(), out.len());
        if len <= 0 {
            return Err(ExtensionError::Abi("device type query failed".into()));
        }
        serde_json::from_slice(&out[..len as usize])
            .map_err(|error| ExtensionError::Abi(format!("parse device types: {error}")))
    }

    pub(crate) fn device_descriptor(&self, type_id: &str) -> Result<Vec<u8>, ExtensionError> {
        let function: Symbol<extern "C" fn(*const u8, usize, *mut u8, usize) -> isize> = unsafe {
            self.library
                .get(b"teilbar_device_descriptor")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let mut out = vec![0_u8; 64 * 1024];
        let len = function(type_id.as_ptr(), type_id.len(), out.as_mut_ptr(), out.len());
        if len <= 0 {
            return Err(ExtensionError::Abi("device descriptor query failed".into()));
        }
        out.truncate(len as usize);
        Ok(out)
    }

    pub(crate) fn device_create(&self, type_id: &str) -> Result<u32, ExtensionError> {
        let function: Symbol<extern "C" fn(*const u8, usize) -> u32> = unsafe {
            self.library
                .get(b"teilbar_device_create")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let handle = function(type_id.as_ptr(), type_id.len());
        if handle == 0 {
            return Err(ExtensionError::Abi(format!(
                "extension could not create device {type_id}"
            )));
        }
        Ok(handle)
    }

    pub(crate) fn device_destroy(&self, handle: u32) {
        if let Ok(function) = unsafe {
            self.library
                .get::<extern "C" fn(u32)>(b"teilbar_device_destroy")
        } {
            function(handle);
        }
    }

    pub(crate) fn device_prepare(
        &self,
        handle: u32,
        sample_rate: u32,
        block_size: u32,
    ) -> Result<(), ExtensionError> {
        let function: Symbol<extern "C" fn(u32, u32, u32) -> i32> = unsafe {
            self.library
                .get(b"teilbar_device_prepare")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        check_status(function(handle, sample_rate, block_size))
    }

    pub(crate) fn device_set_param(
        &self,
        handle: u32,
        id: u64,
        value: f32,
    ) -> Result<(), ExtensionError> {
        let function: Symbol<extern "C" fn(u32, u64, f32) -> i32> = unsafe {
            self.library
                .get(b"teilbar_device_set_param")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        check_status(function(handle, id, value))
    }

    pub(crate) fn device_process(
        &self,
        handle: u32,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), ExtensionError> {
        let function: Symbol<extern "C" fn(u32, *mut f32, u32, u32, *const u8, usize, u64) -> i32> = unsafe {
            self.library
                .get(b"teilbar_device_process")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        check_status(function(
            handle,
            samples.as_mut_ptr(),
            frames,
            channels,
            events.as_ptr(),
            events.len(),
            sample_position,
        ))
    }

    pub(crate) fn device_latency(&self, handle: u32) -> Result<u32, ExtensionError> {
        let function: Symbol<extern "C" fn(u32) -> u32> = unsafe {
            self.library
                .get(b"teilbar_device_latency")
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        Ok(function(handle))
    }

    fn bytes(&self, name: &[u8]) -> Result<Vec<u8>, ExtensionError> {
        let function: Symbol<extern "C" fn() -> NativeBytes> = unsafe {
            self.library
                .get(name)
                .map_err(|error| ExtensionError::MissingExport(error.to_string()))?
        };
        let packed = function();
        Ok(unsafe { slice::from_raw_parts(packed.ptr, packed.len) }.to_vec())
    }
}

unsafe extern "C" fn call_start(
    context: *const c_void,
    caller: u64,
    ptr: *const u8,
    len: usize,
) -> u64 {
    let calls = unsafe { &*(context.cast::<RuntimeCallState>()) };
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    let Ok(request) = teilbar_ext::bitcode::deserialize::<RuntimeCallRequest>(bytes) else {
        return 0;
    };
    calls.start(caller, request)
}

unsafe extern "C" fn call_poll(
    context: *const c_void,
    call: u64,
    out_ptr: *mut u8,
    out_len: usize,
) -> i32 {
    let calls = unsafe { &*(context.cast::<RuntimeCallState>()) };
    let Ok(bytes) = teilbar_ext::bitcode::serialize(&calls.poll(call)) else {
        return -1;
    };
    if out_len < bytes.len() {
        return -1;
    }
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, bytes.len()) };
    i32::try_from(bytes.len()).unwrap_or(-1)
}

unsafe extern "C" fn targets(
    context: *const c_void,
    ptr: *const u8,
    len: usize,
    hash: u64,
    abi: u32,
    out_ptr: *mut u8,
    out_len: usize,
) -> i32 {
    let calls = unsafe { &*(context.cast::<RuntimeCallState>()) };
    let bytes = unsafe { slice::from_raw_parts(ptr, len) };
    let Ok(point) = std::str::from_utf8(bytes) else {
        return -1;
    };
    let Ok(bytes) = teilbar_ext::bitcode::serialize(&calls.targets(point, hash, abi)) else {
        return -1;
    };
    if out_len < bytes.len() {
        return -1;
    }
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, bytes.len()) };
    i32::try_from(bytes.len()).unwrap_or(-1)
}
