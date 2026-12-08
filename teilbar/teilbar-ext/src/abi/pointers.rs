#![allow(unsafe_code)]

const MAX_INPUT_BYTES: usize = 4 * 1024 * 1024;

/// Maximum interleaved samples accepted by one device process call.
pub const MAX_SAMPLES: usize = 1024 * 1024;

/// Reads a UTF-8 string from extension linear memory and passes it to `f`.
///
/// # ABI
///
/// `ptr` is a nonzero byte offset into the guest module's linear memory and
/// `len` is the byte length. Zero or negative pointers, inputs larger than
/// 4 MiB, or invalid UTF-8 return `None`.
pub fn with_str<R>(ptr: i32, len: i32, f: impl FnOnce(&str) -> R) -> Option<R> {
    if ptr <= 0 || len < 0 {
        return None;
    }
    let len = usize::try_from(len).ok()?;
    if len > MAX_INPUT_BYTES {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, len) };
    let text = std::str::from_utf8(bytes).ok()?;
    Some(f(text))
}

/// Calls `f` with a byte slice from extension linear memory.
///
/// # ABI
///
/// `ptr` is a nonzero byte offset into the guest module's linear memory and
/// `len` is the byte length. Negative pointers and inputs larger than 4 MiB
/// return `None`. The slice is valid only for the duration of the call.
pub fn with_bytes<R>(ptr: i32, len: i32, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
    if ptr <= 0 || len < 0 {
        return None;
    }
    let len = usize::try_from(len).ok()?;
    if len > MAX_INPUT_BYTES {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, len) };
    Some(f(bytes))
}

/// Reads a UTF-8 string from a host-provided native pointer.
///
/// # Safety
///
/// The caller must guarantee that `ptr` points to `len` initialized bytes that
/// stay valid for the duration of the call.
pub unsafe fn with_str_ptr<R>(ptr: *const u8, len: usize, f: impl FnOnce(&str) -> R) -> Option<R> {
    let text = unsafe { with_bytes_ptr(ptr, len, |bytes| std::str::from_utf8(bytes).ok().map(f)) };
    text.flatten()
}

/// Calls `f` with a byte slice from a host-provided native pointer.
///
/// # Safety
///
/// The caller must guarantee that `ptr` points to `len` initialized bytes that
/// stay valid for the duration of the call.
pub unsafe fn with_bytes_ptr<R>(
    ptr: *const u8,
    len: usize,
    f: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    if ptr.is_null() || len > MAX_INPUT_BYTES {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    Some(f(bytes))
}

/// Calls `f` with a mutable byte slice from extension linear memory.
///
/// # Safety
///
/// `ptr` must be a writable, aligned guest-memory offset covering `len` bytes.
///
/// # ABI
///
/// `ptr` is a nonzero byte offset into the guest module's linear memory and
/// `len` is the byte length. The caller must ensure the region is writable and
/// stays valid for the duration of the call.
pub unsafe fn with_bytes_mut<R>(ptr: i32, len: i32, f: impl FnOnce(&mut [u8]) -> R) -> Option<R> {
    if ptr <= 0 || len < 0 {
        return None;
    }
    let len = usize::try_from(len).ok()?;
    if len > MAX_INPUT_BYTES {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(ptr as *mut u8, len) };
    Some(f(bytes))
}

/// Calls `f` with a mutable byte slice from a host-provided native pointer.
///
/// # Safety
///
/// The caller must guarantee that `ptr` points to `len` writable bytes that
/// stay valid for the duration of the call.
pub unsafe fn with_bytes_mut_ptr<R>(
    ptr: *mut u8,
    len: usize,
    f: impl FnOnce(&mut [u8]) -> R,
) -> Option<R> {
    if ptr.is_null() || len > MAX_INPUT_BYTES {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
    Some(f(bytes))
}

/// Calls `f` with the interleaved sample slice staged in extension memory.
///
/// # Safety
///
/// `ptr` must be an aligned, writable guest-memory offset covering
/// `frames * channels` `f32` values.
pub unsafe fn with_samples_mut<R>(
    ptr: i32,
    frames: u32,
    channels: u32,
    f: impl FnOnce(&mut [f32]) -> R,
) -> Option<R> {
    let frames = usize::try_from(frames).ok()?;
    let channels = usize::try_from(channels).ok()?;
    let total = frames.checked_mul(channels)?;
    if ptr <= 0 || total > MAX_SAMPLES || (ptr as usize) % align_of::<f32>() != 0 {
        return None;
    }
    let samples = unsafe { std::slice::from_raw_parts_mut(ptr as *mut f32, total) };
    Some(f(samples))
}
