//! Installed-pack manifest facade.
//!
//! Parsing and validation live in `teilbar-ext` so source (`pack.toml`) and
//! installed (`pack.json`) manifests share one contract.

pub use teilbar_ext::manifest::{
    CURRENT_MANIFEST_VERSION, ManifestError, PackEntryPoint, PackInclude, PackManifest,
    is_pack_relative_path,
};
