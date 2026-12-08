pub mod heap;
pub mod pointers;

pub use heap::{alloc, free, packed_pointer};
pub use pointers::MAX_SAMPLES;
pub use pointers::{
    with_bytes, with_bytes_mut, with_bytes_mut_ptr, with_bytes_ptr, with_str, with_str_ptr,
};

/// Current Teilbar extension ABI version.
///
/// Teilbar v1 resets the wire ABI to zero. There is no compatibility guarantee
/// yet; hosts require an exact match with the version reported by the extension.
pub const ABI_VERSION: u32 = 0;

/// Maximum serialized metadata response from an extension.
pub const MAX_OUTPUT_BYTES: usize = 256 * 1024;

/// Status code returned by generated ABI exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum AbiStatus {
    /// The operation succeeded.
    Ok = 0,
    /// A generic extension-side failure.
    Error = -1,
    /// The caller-provided output buffer was too small.
    BufferTooSmall = -2,
    /// No guest-handle instance exists for the provided handle.
    UnknownHandle = -3,
    /// An argument was malformed, such as invalid UTF-8 or a bad pointer.
    InvalidArgument = -4,
    /// The WASM instance exhausted its execution fuel.
    FuelExhausted = -5,
}

impl AbiStatus {
    /// Returns the numeric ABI status code.
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    /// Decodes a numeric ABI status code, returning `None` when unknown.
    #[must_use]
    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Ok),
            -1 => Some(Self::Error),
            -2 => Some(Self::BufferTooSmall),
            -3 => Some(Self::UnknownHandle),
            -4 => Some(Self::InvalidArgument),
            -5 => Some(Self::FuelExhausted),
            _ => None,
        }
    }
}

/// Packs a 32-bit guest pointer and length into one 64-bit return value.
#[must_use]
pub const fn pack_ptr_len(ptr: u32, len: u32) -> u64 {
    (ptr as u64) << 32 | len as u64
}

/// Splits a value produced by [`pack_ptr_len`] into `(ptr, len)`.
#[must_use]
pub const fn unpack_ptr_len(packed: u64) -> (u32, u32) {
    ((packed >> 32) as u32, packed as u32)
}
