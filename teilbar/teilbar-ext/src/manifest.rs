use std::path::{Component, Path};

use crate::serde::{Deserialize, Serialize};

use crate::ABI_VERSION;
use crate::target;

/// One target-specific entrypoint binary inside a pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackEntryPoint {
    /// Relative path to the WASM module or native shared library.
    #[serde(alias = "file")]
    pub entrypoint: String,
    /// Target identifier such as `wasm` or `macos-aarch64`.
    pub target: String,
}

/// Extra file included in a pack build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInclude {
    /// Relative path inside the extension source directory.
    pub path: String,
    /// Optional build target that gates this include.
    #[serde(default)]
    pub target: Option<String>,
}

/// Parsed `pack.json` manifest.
///
/// Teilbar deliberately keeps this manifest small. A host may interpret
/// `capabilities` however it wants; Teilbar does not assign semantics to them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    /// Manifest layout version.
    #[serde(default = "default_manifest_version")]
    pub manifest_version: u32,
    /// Stable extension id; also used as the install directory name.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Vendor string, empty by default.
    #[serde(default)]
    pub vendor: String,
    /// Author namespace used to derive extension point ids.
    #[serde(default)]
    pub author: String,
    /// Human-readable extension version.
    pub version: String,
    /// ABI version; must exactly equal [`crate::ABI_VERSION`].
    pub api_version: u32,
    /// Target-specific entrypoints, in host preference order.
    #[serde(default)]
    pub entrypoints: Vec<PackEntryPoint>,
    /// Source-only asset includes consumed by `cargo teilbar`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<PackInclude>,
    /// Host-defined optional capabilities.
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Optional relative path to a pack image.
    #[serde(default)]
    pub image: Option<String>,
    /// Targets declared for this pack by its author (CLI build/pack config).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
}

/// Current manifest layout version.
pub const CURRENT_MANIFEST_VERSION: u32 = 1;

const fn default_manifest_version() -> u32 {
    1
}

impl PackManifest {
    /// Validates an installed pack manifest.
    ///
    /// Installed packs must declare at least one entrypoint.
    pub fn validate(&self) -> Result<(), ManifestError> {
        self.validate_with_entrypoints(true)
    }

    /// Validates a source manifest used by `cargo teilbar`.
    ///
    /// Source manifests may omit `entrypoints`; the CLI adds the selected
    /// target entrypoint before packing.
    pub fn validate_source(&self) -> Result<(), ManifestError> {
        self.validate_with_entrypoints(false)
    }

    fn validate_with_entrypoints(&self, require_entrypoints: bool) -> Result<(), ManifestError> {
        if self.id.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension id must not be empty".into(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension name must not be empty".into(),
            ));
        }
        if self.version.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension version must not be empty".into(),
            ));
        }
        if require_entrypoints && self.entrypoints.is_empty() {
            return Err(ManifestError::Invalid(
                "extension must declare at least one entrypoint".into(),
            ));
        }
        for entry in &self.entrypoints {
            if entry.entrypoint.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "extension entrypoint must not be empty".into(),
                ));
            }
            if entry.target.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "extension entrypoint target must not be empty".into(),
                ));
            }
            validate_relative_path(&entry.entrypoint, "extension entrypoint")?;
        }
        if self.api_version != ABI_VERSION {
            return Err(ManifestError::UnsupportedApi {
                found: self.api_version,
                expected: ABI_VERSION,
            });
        }
        if let Some(image) = &self.image {
            validate_relative_image(image)?;
        }
        for include in &self.includes {
            validate_relative_path(&include.path, "extension include")?;
            if let Some(target) = &include.target {
                if target::canonical(target).is_none() {
                    return Err(ManifestError::Invalid(format!(
                        "unknown include target: {target}"
                    )));
                }
            }
        }
        if self.manifest_version == 0 || self.manifest_version > CURRENT_MANIFEST_VERSION {
            return Err(ManifestError::UnsupportedManifest {
                found: self.manifest_version,
                expected: CURRENT_MANIFEST_VERSION,
            });
        }
        Ok(())
    }

    /// Returns `true` when the manifest declares `capability`.
    #[must_use]
    pub fn has_capability(&self, capability: &str) -> bool {
        self.capabilities.iter().any(|item| item == capability)
    }

    /// Returns the first entrypoint this host can load, in manifest order.
    #[must_use]
    pub fn entry_for(&self, supports: impl Fn(&str) -> bool) -> Option<&PackEntryPoint> {
        self.entrypoints
            .iter()
            .find(|entry| supports(&entry.target))
    }

    /// Returns the first entrypoint matching a canonical target.
    #[must_use]
    pub fn entry_for_target(&self, wanted: &str) -> Option<&PackEntryPoint> {
        let wanted = target::canonical(wanted)?;
        self.entrypoints
            .iter()
            .find(|entry| target::canonical(&entry.target) == Some(wanted))
    }
}

fn validate_relative_image(image: &str) -> Result<(), ManifestError> {
    validate_relative_path(image, "extension image")
}

fn validate_relative_path(value: &str, label: &str) -> Result<(), ManifestError> {
    if !is_pack_relative_path(value) {
        return Err(ManifestError::Invalid(format!(
            "{label} must be a relative path inside the pack"
        )));
    }
    Ok(())
}

pub fn is_pack_relative_path(value: &str) -> bool {
    let path = Path::new(value);
    !value.trim().is_empty()
        && !path.is_absolute()
        && !path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}

/// Validation failure for an extension manifest or index entry.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum ManifestError {
    /// A required field is empty or a path/identifier is malformed.
    #[error("invalid extension manifest: {0}")]
    Invalid(String),
    /// The manifest targets a different ABI version than this host.
    #[error("unsupported extension API version {found} (host supports {expected})")]
    UnsupportedApi {
        /// Version found in the manifest.
        found: u32,
        /// Version supported by this host.
        expected: u32,
    },
    /// The manifest layout version is unsupported.
    #[error("unsupported manifest version {found} (host supports {expected})")]
    UnsupportedManifest {
        /// Version found in the manifest.
        found: u32,
        /// Version supported by this host.
        expected: u32,
    },
    /// The manifest text or JSON could not be parsed.
    #[error("could not parse extension manifest: {0}")]
    Parse(String),
}

/// Parses a `pack.toml` source manifest.
///
/// Source manifests may omit entrypoints; the CLI adds the selected target
/// before producing the installed `pack.json`.
pub fn parse_source_manifest(text: &str) -> Result<PackManifest, ManifestError> {
    toml::from_str(text).map_err(|error| ManifestError::Parse(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{ABI_VERSION, parse_source_manifest};

    const SOURCE: &str = r#"
manifest_version = 1
id = "com.example.hello"
name = "Hello"
version = "0.1.0"
api_version = 0
targets = ["wasm"]
"#;

    #[test]
    fn parses_a_source_manifest_without_entrypoints() {
        let manifest = parse_source_manifest(SOURCE).expect("source manifest");
        manifest.validate_source().expect("valid source");
        assert_eq!(manifest.id, "com.example.hello");
        assert_eq!(manifest.api_version, ABI_VERSION);
        assert_eq!(manifest.entrypoints.len(), 0);
        assert!(
            manifest.validate().is_err(),
            "installed packs need an entrypoint"
        );
    }

    #[test]
    fn rejects_an_unsupported_api_version() {
        let text = SOURCE.replace("api_version = 0", "api_version = 99");
        let manifest = parse_source_manifest(&text).expect("source manifest");
        assert!(manifest.validate_source().is_err());
    }
}
