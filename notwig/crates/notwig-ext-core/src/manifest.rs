use std::collections::BTreeSet;
use std::path::{Component, Path};

use notwig_core::SchemaVersion;
use serde::{Deserialize, Serialize};

use crate::audio_editor::{AUDIO_SUB_EDITOR_CONTRACT, MAX_AUDIO_SUB_EDITOR_TITLE_BYTES};
use crate::commands::{
    COMMAND_CONTRACT, COMMAND_POINT, MAX_COMMAND_DESCRIPTION_BYTES, MAX_COMMAND_WHEN_BYTES,
};
use crate::teilbar_ext::PACK_API_VERSION;

/// Optional feature an extension declares in its manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtensionCapability {
    /// Provides processor devices.
    #[serde(rename = "device")]
    Device,
    /// Provides custom egui panels for its devices.
    #[serde(rename = "ui.panel")]
    UiPanel,
    /// Contributes commands to the host command registry.
    #[serde(rename = "command")]
    Command,
    /// Contributes audio-editor sub-editors.
    #[serde(rename = "audio_editor")]
    AudioEditor,
    /// Contributes editor bottom panels.
    #[serde(rename = "bottom_panel")]
    BottomPanel,
}

/// One device type declared by an extension manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionDeviceDecl {
    /// Device type id that the extension registers at runtime.
    pub type_id: String,
    /// Schema version for the serialized device spec.
    #[serde(default = "default_schema_version")]
    pub version: SchemaVersion,
    /// Optional display name override.
    #[serde(default)]
    pub name: Option<String>,
}

const fn default_schema_version() -> SchemaVersion {
    SchemaVersion::V0
}

/// One target-specific entrypoint binary inside a package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionEntryPoint {
    /// Relative path to the WASM module or native shared library.
    #[serde(alias = "file")]
    pub entrypoint: String,
    /// Target identifier such as `wasm` or `macos-aarch64`.
    pub target: String,
}

/// Extra file included in a package build.
///
/// Source manifests may list assets to bundle. An optional `target` limits the
/// include to one build target. `cargo notwig-ext` removes this list from the
/// packaged manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionInclude {
    /// Relative path inside the extension source directory.
    pub path: String,
    /// Optional build target that gates this include.
    #[serde(default)]
    pub target: Option<String>,
}

/// One contribution declared by a manifest.
///
/// A command contribution uses [`COMMAND_POINT`]; an audio-editor sub-editor
/// uses [`AUDIO_SUB_EDITOR_POINT`]. A contribution carries the generic envelope
/// (`id`, `point`, `contract`) plus point-specific metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExtensionContribution {
    /// Stable contribution id, namespaced by the owning extension.
    pub id: String,
    /// Extension point id.
    pub point: String,
    /// Contract id and version.
    pub contract: String,
    /// Palette title for command contributions.
    #[serde(default)]
    pub title: Option<String>,
    /// Palette category for command contributions.
    #[serde(default)]
    pub category: Option<String>,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Declarative enablement condition.
    #[serde(default)]
    pub when: Option<String>,
    /// Suggested keybindings as config strings.
    #[serde(default)]
    pub default_bindings: Vec<String>,
    /// Selector ordering for audio-editor sub-editors.
    #[serde(default)]
    pub order: i32,
}

/// Parsed `extension.json` manifest.
///
/// Unknown fields are rejected. Installed packages require at least one
/// entrypoint; source manifests validated by `cargo notwig-ext` may omit them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionManifest {
    /// Manifest layout version. Version 1 is the original device-only layout.
    #[serde(default = "default_manifest_version")]
    pub manifest_version: u32,
    /// Stable extension id; also used as the install directory name.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Vendor string, empty by default.
    #[serde(default)]
    pub vendor: String,
    /// Human-readable extension version.
    pub version: String,
    /// ABI version; must exactly equal [`crate::ABI_VERSION`].
    pub api_version: u32,
    /// Target-specific entrypoints, in host preference order.
    #[serde(default)]
    pub entrypoints: Vec<ExtensionEntryPoint>,
    /// Source-only asset includes consumed by `cargo notwig-ext`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<ExtensionInclude>,
    /// Declared optional capabilities.
    #[serde(default)]
    pub capabilities: Vec<ExtensionCapability>,
    /// Declared device types.
    #[serde(default)]
    pub devices: Vec<ExtensionDeviceDecl>,
    /// Declarations for host extension points.
    #[serde(default)]
    pub contributes: Vec<ExtensionContribution>,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Optional relative path to a package image.
    #[serde(default)]
    pub image: Option<String>,
}

pub const CURRENT_MANIFEST_VERSION: u32 = 2;

const fn default_manifest_version() -> u32 {
    1
}

impl ExtensionManifest {
    /// Validates an installed package manifest.
    ///
    /// Installed packages must declare at least one entrypoint.
    pub fn validate(&self) -> Result<(), ManifestError> {
        self.validate_with_entrypoints(true)
    }

    /// Validates a source manifest used by `cargo notwig-ext`.
    ///
    /// Source manifests omit `entrypoints`; the CLI adds the selected target
    /// entrypoint before packaging.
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
        if self.api_version != PACK_API_VERSION {
            return Err(ManifestError::UnsupportedApi {
                found: self.api_version,
                expected: PACK_API_VERSION,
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
        if !self.contributes.is_empty() && self.manifest_version < 2 {
            return Err(ManifestError::Invalid(
                "contributions require manifest_version 2".into(),
            ));
        }
        let mut contribution_ids = BTreeSet::new();
        for contribution in &self.contributes {
            if contribution.id.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "contribution id must not be empty".into(),
                ));
            }
            if !contribution_ids.insert(&contribution.id) {
                return Err(ManifestError::Invalid(format!(
                    "duplicate contribution id: {}",
                    contribution.id
                )));
            }
            match contribution.point.as_str() {
                COMMAND_POINT => {
                    validate_command_contribution(contribution)?;
                }
                notwig_ext_core::AUDIO_SUB_EDITOR_POINT => {
                    validate_audio_sub_editor_contribution(contribution)?;
                }
                point => {
                    return Err(ManifestError::Invalid(format!(
                        "unsupported extension point: {point}"
                    )));
                }
            }
        }
        let mut seen = BTreeSet::new();
        for device in &self.devices {
            if device.type_id.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "device type id must not be empty".into(),
                ));
            }
            if !seen.insert(&device.type_id) {
                return Err(ManifestError::Invalid(format!(
                    "duplicate device type id: {}",
                    device.type_id
                )));
            }
        }
        Ok(())
    }

    /// Returns command contributions in manifest order.
    pub fn command_contributions(&self) -> impl Iterator<Item = &ExtensionContribution> {
        self.contributes
            .iter()
            .filter(|contribution| contribution.point == COMMAND_POINT)
    }

    /// Returns audio-editor sub-editor contributions in manifest order.
    pub fn audio_sub_editor_contributions(&self) -> impl Iterator<Item = &ExtensionContribution> {
        self.contributes
            .iter()
            .filter(|contribution| contribution.point == notwig_ext_core::AUDIO_SUB_EDITOR_POINT)
    }

    /// Returns `true` when the manifest declares `capability`.
    #[must_use]
    pub fn has_capability(&self, capability: ExtensionCapability) -> bool {
        self.capabilities.contains(&capability)
    }

    /// Returns the first entrypoint this host can load, in manifest order.
    #[must_use]
    pub fn entry_for(&self, supports: impl Fn(&str) -> bool) -> Option<&ExtensionEntryPoint> {
        self.entrypoints
            .iter()
            .find(|entry| supports(&entry.target))
    }

    /// Returns the first entrypoint matching a canonical target.
    #[must_use]
    pub fn entry_for_target(&self, wanted: &str) -> Option<&ExtensionEntryPoint> {
        let wanted = target::canonical(wanted)?;
        self.entrypoints
            .iter()
            .find(|entry| target::canonical(&entry.target) == Some(wanted))
    }
}

fn validate_command_contribution(
    contribution: &ExtensionContribution,
) -> Result<(), ManifestError> {
    if contribution.contract != COMMAND_CONTRACT {
        return Err(ManifestError::Invalid(format!(
            "unsupported command contract: {}",
            contribution.contract
        )));
    }
    let title = contribution.title.as_deref().unwrap_or_default();
    if title.trim().is_empty() {
        return Err(ManifestError::Invalid(format!(
            "command {} must declare a title",
            contribution.id
        )));
    }
    let category = contribution.category.as_deref().unwrap_or_default();
    if category.trim().is_empty() {
        return Err(ManifestError::Invalid(format!(
            "command {} must declare a category",
            contribution.id
        )));
    }
    if contribution
        .description
        .as_deref()
        .is_some_and(|description| description.len() > MAX_COMMAND_DESCRIPTION_BYTES)
    {
        return Err(ManifestError::Invalid(format!(
            "command {} description is too long",
            contribution.id
        )));
    }
    if let Some(when) = &contribution.when {
        if when.len() > MAX_COMMAND_WHEN_BYTES {
            return Err(ManifestError::Invalid(format!(
                "command {} condition is too long",
                contribution.id
            )));
        }
        crate::validate_when(when).map_err(|error| {
            ManifestError::Invalid(format!("command {} {error}", contribution.id))
        })?;
    }
    if contribution.default_bindings.len() > 8 {
        return Err(ManifestError::Invalid(format!(
            "command {} declares too many default bindings",
            contribution.id
        )));
    }
    Ok(())
}

fn validate_audio_sub_editor_contribution(
    contribution: &ExtensionContribution,
) -> Result<(), ManifestError> {
    if contribution.contract != AUDIO_SUB_EDITOR_CONTRACT {
        return Err(ManifestError::Invalid(format!(
            "unsupported audio sub-editor contract: {}",
            contribution.contract
        )));
    }
    let title = contribution.title.as_deref().unwrap_or_default();
    if title.trim().is_empty() {
        return Err(ManifestError::Invalid(format!(
            "audio sub-editor {} must declare a title",
            contribution.id
        )));
    }
    if title.len() > MAX_AUDIO_SUB_EDITOR_TITLE_BYTES {
        return Err(ManifestError::Invalid(format!(
            "audio sub-editor {} title is too long",
            contribution.id
        )));
    }
    let category = contribution.category.as_deref().unwrap_or_default();
    if category.trim().is_empty() {
        return Err(ManifestError::Invalid(format!(
            "audio sub-editor {} must declare a category",
            contribution.id
        )));
    }
    Ok(())
}

fn validate_relative_image(image: &str) -> Result<(), ManifestError> {
    validate_relative_path(image, "extension image")
}

fn validate_relative_path(value: &str, label: &str) -> Result<(), ManifestError> {
    if !is_package_relative_path(value) {
        return Err(ManifestError::Invalid(format!(
            "{label} must be a relative path inside the package"
        )));
    }
    Ok(())
}

pub(crate) fn is_package_relative_path(value: &str) -> bool {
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
    UnsupportedApi { found: u32, expected: u32 },
    /// The manifest layout version is unsupported.
    #[error("unsupported manifest version {found} (host supports {expected})")]
    UnsupportedManifest { found: u32, expected: u32 },
    /// The manifest text or JSON could not be parsed.
    #[error("could not parse extension manifest: {0}")]
    Parse(String),
}

pub mod target {
    /// WebAssembly target, run by `wasmtime` on native and by the browser API on
    /// the web.
    pub const WASM: &str = "wasm";
    /// macOS on Apple Silicon.
    pub const MACOS_AARCH64: &str = "macos-aarch64";
    /// macOS on Intel.
    pub const MACOS_X86_64: &str = "macos-x86_64";
    /// Linux on x86-64.
    pub const LINUX_X86_64: &str = "linux-x86_64";
    /// Linux on 64-bit ARM.
    pub const LINUX_AARCH64: &str = "linux-aarch64";
    /// Windows on x86-64.
    pub const WINDOWS_X86_64: &str = "windows-x86_64";
    /// Windows on 64-bit ARM.
    pub const WINDOWS_AARCH64: &str = "windows-aarch64";

    /// Every canonical target identifier.
    pub const ALL: &[&str] = &[
        MACOS_AARCH64,
        MACOS_X86_64,
        LINUX_X86_64,
        LINUX_AARCH64,
        WINDOWS_X86_64,
        WINDOWS_AARCH64,
        WASM,
    ];

    /// Returns the canonical identifier for a target, accepting common aliases
    /// and Rust target triples.
    #[must_use]
    pub fn canonical(raw: &str) -> Option<&'static str> {
        match raw.trim() {
            WASM | "wasm32-unknown-unknown" | "wasm32" => Some(WASM),
            MACOS_AARCH64 | "macos-arm64" | "aarch64-apple-darwin" => Some(MACOS_AARCH64),
            MACOS_X86_64 | "macos-x64" | "x86_64-apple-darwin" => Some(MACOS_X86_64),
            LINUX_X86_64
            | "linux-x64_86"
            | "linux-x64"
            | "linux-amd64"
            | "x86_64-unknown-linux-gnu" => Some(LINUX_X86_64),
            LINUX_AARCH64 | "linux-arm64" | "aarch64-unknown-linux-gnu" => Some(LINUX_AARCH64),
            WINDOWS_X86_64
            | "windows-x64"
            | "windows-amd64"
            | "x86_64-pc-windows-msvc"
            | "x86_64-pc-windows-gnu" => Some(WINDOWS_X86_64),
            WINDOWS_AARCH64 | "windows-arm64" | "aarch64-pc-windows-msvc" => Some(WINDOWS_AARCH64),
            _ => None,
        }
    }

    /// Returns `true` when this build can load the target.
    ///
    /// WASM is always supported: native uses `wasmtime`, the browser uses the
    /// platform WebAssembly API. Native shared libraries are supported when the
    /// host OS and architecture match.
    #[must_use]
    pub fn is_supported(raw: &str) -> bool {
        match canonical(raw) {
            Some(WASM) => true,
            Some(MACOS_AARCH64) => cfg!(all(target_os = "macos", target_arch = "aarch64")),
            Some(MACOS_X86_64) => cfg!(all(target_os = "macos", target_arch = "x86_64")),
            Some(LINUX_X86_64) => cfg!(all(target_os = "linux", target_arch = "x86_64")),
            Some(LINUX_AARCH64) => cfg!(all(target_os = "linux", target_arch = "aarch64")),
            Some(WINDOWS_X86_64) => cfg!(all(target_os = "windows", target_arch = "x86_64")),
            Some(WINDOWS_AARCH64) => cfg!(all(target_os = "windows", target_arch = "aarch64")),
            _ => false,
        }
    }

    /// Returns the canonical native target for this build, if any.
    #[must_use]
    pub const fn current() -> Option<&'static str> {
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Some(MACOS_AARCH64)
        } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
            Some(MACOS_X86_64)
        } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Some(LINUX_X86_64)
        } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
            Some(LINUX_AARCH64)
        } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Some(WINDOWS_X86_64)
        } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
            Some(WINDOWS_AARCH64)
        } else {
            None
        }
    }

    /// Returns `true` when the target is a native shared library rather than WASM.
    #[must_use]
    pub fn is_native(raw: &str) -> bool {
        canonical(raw).is_some_and(|target| target != WASM)
    }

    /// Returns `true` for the portable WASM target.
    #[must_use]
    pub fn is_wasm(raw: &str) -> bool {
        canonical(raw) == Some(WASM)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn accepts_aliases_and_triples() {
            assert_eq!(canonical("macos-arm64"), Some(MACOS_AARCH64));
            assert_eq!(canonical("aarch64-apple-darwin"), Some(MACOS_AARCH64));
            assert_eq!(canonical("linux-x64_86"), Some(LINUX_X86_64));
            assert_eq!(canonical("wasm32-unknown-unknown"), Some(WASM));
            assert_eq!(canonical("unknown"), None);
        }

        #[test]
        fn wasm_is_always_supported() {
            assert!(is_supported(WASM));
            assert!(is_supported("wasm32-unknown-unknown"));
        }
    }
}
