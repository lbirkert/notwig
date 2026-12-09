//! Browser WASM instance and Teilbar ABI calls.

use std::sync::Arc;

use js_sys::{Array, BigInt, Function, Reflect, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;

use crate::WebError;
use crate::call_state::WebCallState;
use crate::glue::{HostGlue, read_guest};

const MAX_OUTPUT_BYTES: usize = 256 * 1024;

pub(super) struct WebInstance {
    _instance: js_sys::WebAssembly::Instance,
    glue: HostGlue,
    memory: js_sys::WebAssembly::Memory,
    alloc: Function,
    free: Function,
    load: Option<Function>,
    registrations: Option<Function>,
    update_assets: Option<Function>,
    task_start: Option<Function>,
    task_poll: Option<Function>,
    task_release: Option<Function>,
    device_types: Option<Function>,
    device_descriptor: Option<Function>,
    device_create: Option<Function>,
    device_destroy: Option<Function>,
    device_prepare: Option<Function>,
    device_set_param: Option<Function>,
    device_process: Option<Function>,
    device_latency: Option<Function>,
}

impl WebInstance {
    pub(super) fn instantiate(
        bytes: &[u8],
        extension_id: &str,
        calls: Arc<WebCallState>,
    ) -> Result<Self, WebError> {
        let bytes = Uint8Array::from(bytes);
        let module = js_sys::WebAssembly::Module::new(&bytes).map_err(WebError::from_js)?;
        let (glue, imports) = HostGlue::new(extension_id, calls);
        let instance =
            js_sys::WebAssembly::Instance::new(&module, &imports).map_err(WebError::from_js)?;
        let exports = instance.exports();
        let memory = Reflect::get(&exports, &JsValue::from_str("memory"))
            .map_err(WebError::from_js)?
            .dyn_into::<js_sys::WebAssembly::Memory>()
            .map_err(|_| WebError::new("missing memory export"))?;
        glue.bind_memory(&memory);

        let version = function(&exports, "teilbar_abi_version")
            .ok_or_else(|| WebError::new("missing teilbar_abi_version"))?;
        let version = call_i32(&version, &[])?;
        if version != i32::try_from(teilbar_ext::ABI_VERSION).unwrap_or(-1) {
            return Err(WebError::new(format!(
                "ABI version {version} does not match host {}",
                teilbar_ext::ABI_VERSION
            )));
        }
        let alloc = function(&exports, "teilbar_alloc")
            .ok_or_else(|| WebError::new("missing teilbar_alloc"))?;
        let free = function(&exports, "teilbar_free")
            .ok_or_else(|| WebError::new("missing teilbar_free"))?;
        let load = function(&exports, "teilbar_ext_load");
        if let Some(load) = &load {
            let status = call_i32(load, &[])?;
            if status != 0 {
                return Err(WebError::new("extension load failed"));
            }
        }
        let instance = Self {
            _instance: instance,
            glue,
            memory,
            alloc,
            free,
            load,
            registrations: function(&exports, "teilbar_ext_registrations"),
            update_assets: function(&exports, "teilbar_ext_update_assets"),
            task_start: function(&exports, "teilbar_task_start"),
            task_poll: function(&exports, "teilbar_task_poll"),
            task_release: function(&exports, "teilbar_task_release"),
            device_types: function(&exports, "teilbar_device_types"),
            device_descriptor: function(&exports, "teilbar_device_descriptor"),
            device_create: function(&exports, "teilbar_device_create"),
            device_destroy: function(&exports, "teilbar_device_destroy"),
            device_prepare: function(&exports, "teilbar_device_prepare"),
            device_set_param: function(&exports, "teilbar_device_set_param"),
            device_process: function(&exports, "teilbar_device_process"),
            device_latency: function(&exports, "teilbar_device_latency"),
        };
        let _ = &instance.load;
        Ok(instance)
    }

    fn global_name(&self) -> &str {
        &self.glue.global_name
    }

    pub(super) fn update_assets(&mut self, bytes: &[u8]) -> Result<(), WebError> {
        let Some(update) = self.update_assets.clone() else {
            return Ok(());
        };
        let (ptr, len) = self.write_input(bytes)?;
        let status = call_i32(&update, &[ptr.into(), len.into()]);
        self.free_input(ptr, len);
        status.map(|_| ())
    }

    pub(super) fn registrations(
        &mut self,
    ) -> Result<Option<teilbar_ext::PackRegistrations>, WebError> {
        let Some(registrations) = self.registrations.clone() else {
            return Ok(None);
        };
        let packed = call_u64(&registrations, &[])?;
        let bytes = self.read_packed(packed)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| WebError::new(format!("parse registrations: {error}")))
    }

    pub(super) fn start_task(
        &mut self,
        task_id: u64,
        request: &teilbar_ext::RuntimeRequest,
    ) -> Result<u64, WebError> {
        let Some(start) = self.task_start.clone() else {
            return Err(WebError::new("missing teilbar_task_start"));
        };
        let bytes = teilbar_ext::bitcode::serialize(request)
            .map_err(|error| WebError::new(format!("encode task request: {error}")))?;
        let (ptr, len) = self.write_input(&bytes)?;
        let result = call_i32(
            &start,
            &[
                JsValue::from(i32::try_from(task_id).unwrap_or(-1)),
                ptr.into(),
                len.into(),
            ],
        );
        self.free_input(ptr, len);
        result.and_then(|task| u64::try_from(task).map_err(|_| WebError::new("task id overflow")))
    }

    pub(super) fn poll_task(&mut self, task: u64) -> Result<teilbar_ext::TaskPoll, WebError> {
        let Some(poll) = self.task_poll.clone() else {
            return Err(WebError::new("missing teilbar_task_poll"));
        };
        let packed = call_u64(&poll, &[JsValue::from(i32::try_from(task).unwrap_or(-1))])?;
        let bytes = self.read_packed(packed)?;
        teilbar_ext::bitcode::deserialize(&bytes)
            .map_err(|error| WebError::new(format!("decode task poll: {error}")))
    }

    pub(super) fn release_task(&mut self, task: u64) {
        if let Some(release) = self.task_release.clone() {
            let _ = release.call1(
                &JsValue::UNDEFINED,
                &JsValue::from(i32::try_from(task).unwrap_or(-1)),
            );
        }
    }

    pub(super) fn device_types(&mut self) -> Result<Vec<String>, WebError> {
        let Some(function) = self.device_types.clone() else {
            return Ok(Vec::new());
        };
        let out = self.alloc_output()?;
        let len = call_i32(&function, &[out.0.into(), out.1.into()])?;
        if len <= 0 {
            return Err(WebError::new("device type query failed"));
        }
        let bytes = read_guest(self.global_name(), out.0, len)
            .ok_or_else(|| WebError::new("device type read failed"))?;
        serde_json::from_slice(&bytes)
            .map_err(|error| WebError::new(format!("parse device types: {error}")))
    }

    pub(super) fn device_descriptor(&mut self, type_id: &str) -> Result<Vec<u8>, WebError> {
        let Some(function) = self.device_descriptor.clone() else {
            return Err(WebError::new("missing device descriptor export"));
        };
        let (type_ptr, type_len) = self.write_input(type_id.as_bytes())?;
        let out = self.alloc_output()?;
        let len = call_i32(
            &function,
            &[type_ptr.into(), type_len.into(), out.0.into(), out.1.into()],
        );
        self.free_input(type_ptr, type_len);
        let len = len?;
        if len <= 0 {
            return Err(WebError::new("device descriptor query failed"));
        }
        read_guest(self.global_name(), out.0, len)
            .ok_or_else(|| WebError::new("device descriptor read failed"))
    }

    pub(super) fn device_create(&mut self, type_id: &str) -> Result<u32, WebError> {
        let Some(function) = self.device_create.clone() else {
            return Err(WebError::new("missing device create export"));
        };
        let (ptr, len) = self.write_input(type_id.as_bytes())?;
        let result = call_i32(&function, &[ptr.into(), len.into()]);
        self.free_input(ptr, len);
        result.and_then(|handle| {
            u32::try_from(handle).map_err(|_| WebError::new("device handle overflow"))
        })
    }

    pub(super) fn device_destroy(&mut self, handle: u32) {
        if let Some(function) = self.device_destroy.clone() {
            let _ = function.call1(&JsValue::UNDEFINED, &JsValue::from(handle));
        }
    }

    pub(super) fn device_prepare(
        &mut self,
        handle: u32,
        sample_rate: u32,
        block_size: u32,
    ) -> Result<(), WebError> {
        let Some(function) = self.device_prepare.clone() else {
            return Err(WebError::new("missing device prepare export"));
        };
        check_status(call_i32(
            &function,
            &[handle.into(), sample_rate.into(), block_size.into()],
        )?)
    }

    pub(super) fn device_set_param(
        &mut self,
        handle: u32,
        id: u64,
        value: f32,
    ) -> Result<(), WebError> {
        let Some(function) = self.device_set_param.clone() else {
            return Err(WebError::new("missing device set_param export"));
        };
        check_status(call_i32(
            &function,
            &[handle.into(), JsValue::from(id as f64), value.into()],
        )?)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn device_process(
        &mut self,
        handle: u32,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), WebError> {
        let Some(function) = self.device_process.clone() else {
            return Err(WebError::new("missing device process export"));
        };
        let bytes = samples.len() * 4;
        let samples_ptr = call_i32(
            &self.alloc,
            &[JsValue::from(i32::try_from(bytes).unwrap_or(-1))],
        )?;
        let (events_ptr, events_len) = if events.is_empty() {
            (0, 0)
        } else {
            self.write_input(events)?
        };
        let mut encoded = Vec::with_capacity(bytes);
        for sample in samples.iter().copied() {
            encoded.extend_from_slice(&sample.to_le_bytes());
        }
        self.write_bytes(samples_ptr, &encoded)?;
        let status = call_i32(
            &function,
            &[
                handle.into(),
                samples_ptr.into(),
                frames.into(),
                channels.into(),
                events_ptr.into(),
                events_len.into(),
                JsValue::from(sample_position as f64),
            ],
        );
        if events_len > 0 {
            self.free_input(events_ptr, events_len);
        }
        let out = read_guest(
            self.global_name(),
            samples_ptr,
            i32::try_from(bytes).unwrap_or(-1),
        )
        .unwrap_or_default();
        for (index, chunk) in out.chunks_exact(4).enumerate() {
            if let Some(sample) = samples.get_mut(index) {
                *sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            }
        }
        let _ = self.free.call2(
            &JsValue::UNDEFINED,
            &JsValue::from(samples_ptr),
            &JsValue::from(i32::try_from(bytes).unwrap_or(i32::MAX)),
        );
        status.and_then(check_status)
    }

    pub(super) fn device_latency(&mut self, handle: u32) -> Result<u32, WebError> {
        let Some(function) = self.device_latency.clone() else {
            return Err(WebError::new("missing device latency export"));
        };
        call_i32(&function, &[handle.into()]).and_then(|latency| {
            u32::try_from(latency).map_err(|_| WebError::new("latency overflow"))
        })
    }

    fn alloc_output(&mut self) -> Result<(i32, i32), WebError> {
        let cap = 64 * 1024;
        let ptr = call_i32(&self.alloc, &[JsValue::from(cap)])?;
        Ok((ptr, cap))
    }

    fn write_input(&mut self, bytes: &[u8]) -> Result<(i32, i32), WebError> {
        let len = i32::try_from(bytes.len()).map_err(|_| WebError::new("input too large"))?;
        let ptr = call_i32(&self.alloc, &[JsValue::from(len)])?;
        self.write_bytes(ptr, bytes)?;
        Ok((ptr, len))
    }

    fn free_input(&mut self, ptr: i32, len: i32) {
        let _ = self.free.call2(
            &JsValue::UNDEFINED,
            &JsValue::from(ptr),
            &JsValue::from(len),
        );
    }

    fn write_bytes(&self, ptr: i32, bytes: &[u8]) -> Result<(), WebError> {
        let view = Uint8Array::new(&self.memory.buffer());
        let start = u32::try_from(ptr).map_err(|_| WebError::new("negative pointer"))?;
        let end = start
            .checked_add(u32::try_from(bytes.len()).map_err(|_| WebError::new("buffer too large"))?)
            .ok_or_else(|| WebError::new("pointer overflow"))?;
        if end > view.length() {
            return Err(WebError::new("out-of-bounds write"));
        }
        view.subarray(start, end).copy_from(bytes);
        Ok(())
    }

    fn read_packed(&mut self, packed: u64) -> Result<Vec<u8>, WebError> {
        let ptr =
            i32::try_from(packed >> 32).map_err(|_| WebError::new("negative result pointer"))?;
        let len =
            i32::try_from(packed as u32).map_err(|_| WebError::new("negative result length"))?;
        if len <= 0 || usize::try_from(len).unwrap_or(usize::MAX) > MAX_OUTPUT_BYTES {
            return Err(WebError::new("invalid result length"));
        }
        let bytes = read_guest(self.global_name(), ptr, len)
            .ok_or_else(|| WebError::new("result read failed"))?;
        self.free_input(ptr, len);
        Ok(bytes)
    }
}

fn function(exports: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(exports, &JsValue::from_str(name))
        .ok()?
        .dyn_into::<Function>()
        .ok()
}

fn call(function: &Function, args: &[JsValue]) -> Result<JsValue, WebError> {
    let array = Array::new();
    for arg in args {
        array.push(arg);
    }
    Reflect::apply(function, &JsValue::UNDEFINED, &array).map_err(WebError::from_js)
}

fn call_i32(function: &Function, args: &[JsValue]) -> Result<i32, WebError> {
    let value = call(function, args)?;
    value
        .as_f64()
        .map(|value| value as i32)
        .ok_or_else(|| WebError::new("export did not return a number"))
}

fn call_u64(function: &Function, args: &[JsValue]) -> Result<u64, WebError> {
    let value = call(function, args)?;
    let big = value
        .dyn_into::<BigInt>()
        .map_err(|_| WebError::new("export did not return i64"))?;
    let text = big
        .to_string(10)
        .map_err(|error| WebError::new(format!("{error:?}")))?
        .as_string()
        .unwrap_or_default();
    text.parse::<u64>()
        .map_err(|_| WebError::new("invalid i64 result"))
}

fn check_status(status: i32) -> Result<(), WebError> {
    match teilbar_ext::AbiStatus::from_i32(status) {
        Some(teilbar_ext::AbiStatus::Ok) => Ok(()),
        Some(other) => Err(WebError::new(format!("extension returned {other:?}"))),
        None => Err(WebError::new(format!("unknown status {status}"))),
    }
}
