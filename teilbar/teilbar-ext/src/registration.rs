//! Runtime registration descriptors exported after the load phase.

use serde::{Deserialize, Serialize};

/// Current runtime registration manifest version.
pub const REGISTRATION_MANIFEST_VERSION: u32 = 2;

/// One extension point declared during preload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionPointDescriptor {
    /// Stable namespaced point id.
    pub id: String,
    /// Structural hash compiled into the declaring extension, when typed.
    #[serde(default)]
    pub hash: Option<u64>,
    /// ABI version compiled into the declaring extension, when typed.
    #[serde(default)]
    pub abi_version: Option<u32>,
    /// Minimum number of implementations required on this point.
    #[serde(default)]
    pub min_count: u32,
    /// Maximum number of implementations, when bounded.
    #[serde(default)]
    pub max_count: Option<u32>,
}

/// One shared state value declared by a pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateDescriptor {
    /// Stable type-derived state id.
    pub id: String,
}

/// One typed interface implementation registered on an extension point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedInterfaceDescriptor {
    /// Point the implementation belongs to.
    pub point: String,
    /// Stable implementation id used as the runtime route target.
    pub implementation_id: String,
    /// Structural hash derived from the trait path.
    pub hash: u64,
    /// Interface ABI version.
    pub abi_version: u32,
    /// Key families this implementation belongs to, when registered by key.
    #[serde(default)]
    pub families: Vec<String>,
}

/// Bounded registration manifest returned by a loaded extension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackRegistrations {
    /// Manifest schema version.
    #[serde(default = "manifest_version")]
    pub version: u32,
    /// Points declared during preload.
    #[serde(default)]
    pub points: Vec<ExtensionPointDescriptor>,
    /// Shared state values declared during preload.
    #[serde(default)]
    pub states: Vec<StateDescriptor>,
    /// Typed interface implementations registered during load.
    #[serde(default)]
    pub typed_interfaces: Vec<TypedInterfaceDescriptor>,
    /// Points this pack replaces globally.
    #[serde(default)]
    pub replaces: Vec<String>,
    /// Points declared with `requires`.
    #[serde(default)]
    pub requires: Vec<String>,
    /// Points used by `add`/`replace` but not defined by this pack.
    #[serde(default)]
    pub dependencies: Vec<String>,
}

const fn manifest_version() -> u32 {
    REGISTRATION_MANIFEST_VERSION
}

impl Default for PackRegistrations {
    fn default() -> Self {
        Self {
            version: REGISTRATION_MANIFEST_VERSION,
            points: Vec::new(),
            states: Vec::new(),
            typed_interfaces: Vec::new(),
            replaces: Vec::new(),
            requires: Vec::new(),
            dependencies: Vec::new(),
        }
    }
}
