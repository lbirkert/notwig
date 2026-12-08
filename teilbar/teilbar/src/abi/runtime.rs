//! Host state and the `teilbar.runtime` imports visible to WASM extensions.

use std::sync::Arc;

use wasmtime::{Caller, Linker, StoreLimits};

use crate::call_state::RuntimeCallState;
use crate::error::{ExtensionError, wasm_err};

/// Upper bound for one `log`/`notify` message, including invalid input.
///
/// Guest logging is best-effort diagnostics, not a data channel. Capping the
/// copy keeps a guest from spending an unbounded amount of host time or stack
/// space in an import call and keeps the audio path allocation-free when no
/// tracing subscriber is interested in the message.
const MAX_HOST_LOG_BYTES: usize = 8 * 1024;

pub(super) struct RuntimeState {
    pub(super) extension_id: String,
    pub(super) limits: StoreLimits,
    pub(super) calls: Arc<RuntimeCallState>,
}

pub(super) fn install(linker: &mut Linker<RuntimeState>) -> Result<(), ExtensionError> {
    linker
        .func_wrap(
            "teilbar.runtime",
            "log",
            |mut caller: Caller<'_, RuntimeState>, level: i32, ptr: i32, len: i32| {
                let level = match level {
                    0 => tracing::Level::DEBUG,
                    1 => tracing::Level::INFO,
                    _ => tracing::Level::WARN,
                };
                if !tracing::level_enabled!(level) {
                    return;
                }
                with_bounded_text(&mut caller, ptr, len, |text, truncated, state| {
                    let extension = state.extension_id.as_str();
                    match level {
                        tracing::Level::DEBUG => {
                            tracing::debug!(extension, truncated, "{text}");
                        }
                        tracing::Level::INFO => {
                            tracing::info!(extension, truncated, "{text}");
                        }
                        _ => {
                            tracing::warn!(extension, truncated, "{text}");
                        }
                    }
                });
            },
        )
        .map_err(wasm_err)?;
    linker
        .func_wrap(
            "teilbar.runtime",
            "notify",
            |mut caller: Caller<'_, RuntimeState>, ptr: i32, len: i32| {
                if !tracing::enabled!(tracing::Level::INFO) {
                    return;
                }
                with_bounded_text(&mut caller, ptr, len, |text, truncated, state| {
                    let extension = state.extension_id.as_str();
                    tracing::info!(extension, truncated, "{text}");
                });
            },
        )
        .map_err(wasm_err)?;
    linker
        .func_wrap(
            "teilbar.runtime",
            "call_start",
            |mut caller: Caller<'_, RuntimeState>, caller_task: i32, ptr: i32, len: i32| -> i32 {
                let Some(bytes) = read_guest_bytes(&mut caller, ptr, len) else {
                    return -1;
                };
                let Ok(request) =
                    teilbar_ext::bitcode::deserialize::<teilbar_ext::RuntimeCallRequest>(&bytes)
                else {
                    return -1;
                };
                let Ok(caller_task) = u64::try_from(caller_task) else {
                    return -1;
                };
                let call = caller.data().calls.start(caller_task, request);
                i32::try_from(call).unwrap_or(-1)
            },
        )
        .map_err(wasm_err)?;
    linker
        .func_wrap(
            "teilbar.runtime",
            "call_poll",
            |mut caller: Caller<'_, RuntimeState>, call: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let Ok(call) = u64::try_from(call) else {
                    return -1;
                };
                let poll = caller.data().calls.poll(call);
                let Ok(bytes) = teilbar_ext::bitcode::serialize(&poll) else {
                    return -1;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, &bytes)
                    .map_or(-2, |len| i32::try_from(len).unwrap_or(-2))
            },
        )
        .map_err(wasm_err)?;
    linker
        .func_wrap(
            "teilbar.runtime",
            "targets",
            |mut caller: Caller<'_, RuntimeState>,
             point_ptr: i32,
             point_len: i32,
             trait_hash: i64,
             abi_version: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(point) = read_guest_bytes(&mut caller, point_ptr, point_len) else {
                    return -1;
                };
                let Ok(point) = String::from_utf8(point) else {
                    return -1;
                };
                let Ok(abi_version) = u32::try_from(abi_version) else {
                    return -1;
                };
                let trait_hash = u64::try_from(trait_hash).unwrap_or(0);
                let targets = caller.data().calls.targets(&point, trait_hash, abi_version);
                let Ok(bytes) = teilbar_ext::bitcode::serialize(&targets) else {
                    return -1;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, &bytes)
                    .map_or(-2, |len| i32::try_from(len).unwrap_or(-2))
            },
        )
        .map_err(wasm_err)?;
    Ok(())
}

fn read_guest_bytes(caller: &mut Caller<'_, RuntimeState>, ptr: i32, len: i32) -> Option<Vec<u8>> {
    let memory = caller.get_export("memory")?.into_memory()?;
    let start = usize::try_from(ptr).ok()?;
    let len = usize::try_from(len).ok()?;
    let end = start.checked_add(len)?;
    let data = memory.data(&*caller);
    if end > data.len() {
        return None;
    }
    Some(data[start..end].to_vec())
}

fn write_guest_bytes(
    caller: &mut Caller<'_, RuntimeState>,
    ptr: i32,
    cap: i32,
    bytes: &[u8],
) -> Option<usize> {
    let memory = caller.get_export("memory")?.into_memory()?;
    let start = usize::try_from(ptr).ok()?;
    let cap = usize::try_from(cap).ok()?;
    if bytes.len() > cap {
        return None;
    }
    let end = start.checked_add(bytes.len())?;
    let data = memory.data_mut(&mut *caller);
    if end > data.len() {
        return None;
    }
    data[start..end].copy_from_slice(bytes);
    Some(bytes.len())
}

/// Borrows a capped, lossily decoded view of guest text without allocating for
/// valid UTF-8. `truncated` reports that the guest message exceeded the cap.
fn with_bounded_text<R>(
    caller: &mut Caller<'_, RuntimeState>,
    ptr: i32,
    len: i32,
    f: impl FnOnce(&str, bool, &RuntimeState) -> R,
) -> Option<R> {
    let memory = caller.get_export("memory")?.into_memory()?;
    let start = usize::try_from(ptr).ok()?;
    let len = usize::try_from(len).ok()?;
    let end = start.checked_add(len)?;
    let data = memory.data(&*caller);
    if end > data.len() {
        return None;
    }
    let kept = len.min(MAX_HOST_LOG_BYTES);
    let mut buffer = [0_u8; MAX_HOST_LOG_BYTES];
    buffer[..kept].copy_from_slice(&data[start..start + kept]);
    let text = String::from_utf8_lossy(&buffer[..kept]);
    Some(f(&text, kept < len, caller.data()))
}
