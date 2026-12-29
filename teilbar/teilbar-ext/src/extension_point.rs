//! Typed extension points resolved through the in-process catalog.

/// One typed extension point.
pub trait ExtensionPoint: Copy + Send + Sync {
    /// Object-safe contract trait implemented by this point.
    type Interface: ?Sized + Send + Sync + 'static;

    /// Stable namespaced point id.
    fn id() -> String;

    /// Concrete target id for this point value.
    fn target_id(&self) -> String {
        Self::id()
    }

    /// Family id used by keyed bulk lookups.
    fn all_target_id() -> Option<String> {
        None
    }

    /// Minimum number of implementations required by this point.
    const MIN_COUNT: u32;
    /// Maximum number of implementations allowed by this point.
    const MAX_COUNT: Option<u32>;
    /// Structural interface hash.
    const HASH: u64;
    /// Interface ABI version.
    const ABI_VERSION: u32;
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Hashes one key string with the same FNV-1a used by generated interfaces.
#[must_use]
pub fn extension_key_hash(key: &str) -> u64 {
    let mut hash = FNV_OFFSET;
    for byte in key.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Returns the stable target id for one keyed implementation.
#[must_use]
pub fn extension_key_target(key: &str, interface_hash: u64) -> String {
    format!(
        "{:016x}",
        extension_key_hash(key) ^ interface_hash.rotate_left(17)
    )
}
