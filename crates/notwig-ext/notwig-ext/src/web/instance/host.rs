//! JavaScript host glue for browser WASM imports.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use js_sys::{Function, Object, Reflect, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

use super::status::js_error;
use crate::call_state::HostCallState;
use crate::error::ExtensionError;

/// Keep guest log/notify calls bounded in the browser glue.
///
/// The browser `WebAssembly` API provides no fuel metering or host-side linear
/// memory cap, so the only enforceable limit here is how much text one import
/// copies and decodes.
const MAX_HOST_LOG_BYTES: i32 = 8 * 1024;

static INSTANCE_COUNTER: AtomicU32 = AtomicU32::new(0);
static CLOSURE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[allow(clippy::type_complexity)]
struct CallClosures {
    _start: Closure<dyn Fn(i32, i32, i32) -> i32>,
    _poll: Closure<dyn Fn(i32, i32, i32) -> i32>,
    _targets: Closure<dyn Fn(i32, i32, i64, i32, i32, i32) -> i32>,
}

thread_local! {
    static CALL_CLOSURES: RefCell<BTreeMap<u64, CallClosures>> = const { RefCell::new(BTreeMap::new()) };
}

pub(super) struct HostGlue {
    pub(super) global_name: String,
    pub(super) host: Object,
    closure_key: u64,
}

impl Drop for HostGlue {
    fn drop(&mut self) {
        CALL_CLOSURES.with(|closures| {
            closures.borrow_mut().remove(&self.closure_key);
        });
    }
}

impl HostGlue {
    pub(super) fn new(
        extension_id: &str,
        calls: Arc<HostCallState>,
    ) -> Result<(Self, Object), ExtensionError> {
        let global_name = format!(
            "__notwig_extension_{}",
            INSTANCE_COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let global = js_sys::global();
        let host = Object::new();
        Reflect::set(&host, &JsValue::from_str("mem"), &JsValue::NULL).map_err(js_error)?;
        Reflect::set(
            &host,
            &JsValue::from_str("id"),
            &JsValue::from_str(extension_id),
        )
        .map_err(js_error)?;
        Reflect::set(&global, &JsValue::from_str(&global_name), host.as_ref()).map_err(js_error)?;

        let log = Function::new_with_args(
            "level, ptr, len",
            &format!(
                "const s=globalThis['{global_name}'];if(s.mem){{const n=Math.min(Math.max(len,0),{MAX_HOST_LOG_BYTES});const m=new Uint8Array(s.mem.buffer);const t=new TextDecoder().decode(m.subarray(ptr,ptr+n))+(len>n?'…':'');(level===0?console.debug:level===1?console.info:console.warn)('['+s.id+'] '+t);}}"
            ),
        );
        let notify = Function::new_with_args(
            "ptr, len",
            &format!(
                "const s=globalThis['{global_name}'];if(s.mem){{const n=Math.min(Math.max(len,0),{MAX_HOST_LOG_BYTES});const m=new Uint8Array(s.mem.buffer);const t=new TextDecoder().decode(m.subarray(ptr,ptr+n))+(len>n?'…':'');console.info('['+s.id+'] '+t);}}"
            ),
        );

        let call_start_name = global_name.clone();
        let call_start_calls = Arc::clone(&calls);
        let call_start =
            Closure::<dyn Fn(i32, i32, i32) -> i32>::new(move |caller: i32, ptr: i32, len: i32| {
                let Some(bytes) = read_guest(&call_start_name, ptr, len) else {
                    return -1;
                };
                let Ok(request) =
                    notwig_ext_api::bitcode::deserialize::<notwig_ext_api::HostCallRequest>(&bytes)
                else {
                    return -1;
                };
                let Ok(caller) = u64::try_from(caller) else {
                    return -1;
                };
                let call = call_start_calls.start(caller, request);
                i32::try_from(call).unwrap_or(-1)
            });

        let call_poll_name = global_name.clone();
        let call_poll_calls = Arc::clone(&calls);
        let call_poll = Closure::<dyn Fn(i32, i32, i32) -> i32>::new(
            move |call: i32, out_ptr: i32, out_cap: i32| {
                let Ok(call) = u64::try_from(call) else {
                    return -1;
                };
                let poll = call_poll_calls.poll(call);
                let Ok(bytes) = notwig_ext_api::bitcode::serialize(&poll) else {
                    return -1;
                };
                write_guest(&call_poll_name, out_ptr, out_cap, &bytes)
                    .map_or(-2, |len| i32::try_from(len).unwrap_or(-2))
            },
        );

        let targets_name = global_name.clone();
        let targets_calls = Arc::clone(&calls);
        let targets = Closure::<dyn Fn(i32, i32, i64, i32, i32, i32) -> i32>::new(
            move |point_ptr: i32,
                  point_len: i32,
                  trait_hash: i64,
                  abi_version: i32,
                  out_ptr: i32,
                  out_cap: i32| {
                let Some(point) = read_guest(&targets_name, point_ptr, point_len) else {
                    return -1;
                };
                let Ok(point) = String::from_utf8(point) else {
                    return -1;
                };
                let Ok(abi_version) = u32::try_from(abi_version) else {
                    return -1;
                };
                let trait_hash = u64::try_from(trait_hash).unwrap_or(0);
                let targets = targets_calls.targets(&point, trait_hash, abi_version);
                let Ok(bytes) = notwig_ext_api::bitcode::serialize(&targets) else {
                    return -1;
                };
                write_guest(&targets_name, out_ptr, out_cap, &bytes)
                    .map_or(-2, |len| i32::try_from(len).unwrap_or(-2))
            },
        );

        let host_imports = Object::new();
        Reflect::set(&host_imports, &JsValue::from_str("log"), log.as_ref()).map_err(js_error)?;
        Reflect::set(&host_imports, &JsValue::from_str("notify"), notify.as_ref())
            .map_err(js_error)?;
        Reflect::set(
            &host_imports,
            &JsValue::from_str("call_start"),
            call_start.as_ref(),
        )
        .map_err(js_error)?;
        Reflect::set(
            &host_imports,
            &JsValue::from_str("call_poll"),
            call_poll.as_ref(),
        )
        .map_err(js_error)?;
        Reflect::set(
            &host_imports,
            &JsValue::from_str("targets"),
            targets.as_ref(),
        )
        .map_err(js_error)?;
        let imports = Object::new();
        Reflect::set(
            &imports,
            &JsValue::from_str("notwig.host"),
            host_imports.as_ref(),
        )
        .map_err(js_error)?;
        let closure_key = CLOSURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        CALL_CLOSURES.with(|closures| {
            closures.borrow_mut().insert(
                closure_key,
                CallClosures {
                    _start: call_start,
                    _poll: call_poll,
                    _targets: targets,
                },
            );
        });
        Ok((
            Self {
                global_name,
                host,
                closure_key,
            },
            imports,
        ))
    }

    pub(super) fn bind_memory(
        &self,
        memory: &js_sys::WebAssembly::Memory,
    ) -> Result<(), ExtensionError> {
        Reflect::set(&self.host, &JsValue::from_str("mem"), memory.as_ref())
            .map(|_| ())
            .map_err(js_error)
    }
}

fn host_memory(global_name: &str) -> Option<js_sys::WebAssembly::Memory> {
    let global = js_sys::global();
    let host = Reflect::get(&global, &JsValue::from_str(global_name)).ok()?;
    let memory = Reflect::get(&host, &JsValue::from_str("mem")).ok()?;
    memory.dyn_into().ok()
}

fn read_guest(global_name: &str, ptr: i32, len: i32) -> Option<Vec<u8>> {
    let start = u32::try_from(ptr).ok()?;
    let len = u32::try_from(len).ok()?;
    let end = start.checked_add(len)?;
    let memory = host_memory(global_name)?;
    let view = Uint8Array::new(&memory.buffer());
    if end > view.length() {
        return None;
    }
    Some(view.subarray(start, end).to_vec())
}

fn write_guest(global_name: &str, ptr: i32, cap: i32, bytes: &[u8]) -> Option<usize> {
    let start = u32::try_from(ptr).ok()?;
    let cap = u32::try_from(cap).ok()?;
    if bytes.len() > usize::try_from(cap).ok()? {
        return None;
    }
    let end = start.checked_add(u32::try_from(bytes.len()).ok()?)?;
    let memory = host_memory(global_name)?;
    let view = Uint8Array::new(&memory.buffer());
    if end > view.length() {
        return None;
    }
    view.subarray(start, end).copy_from(bytes);
    Some(bytes.len())
}
