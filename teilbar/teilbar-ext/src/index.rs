use serde::{Deserialize, Serialize};

use crate::ABI_VERSION;
use crate::manifest::{ManifestError, is_package_relative_path};
use crate::target;

/// One downloadable package in an extension index entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionIndexUrl {
    /// Download URL for the package ZIP.
    pub url: String,
    /// SHA-256 of the ZIP as a hex digest.
    pub hash: String,
    /// Compressed ZIP size in bytes; `0` means unknown.
    #[serde(default)]
    pub size: u64,
    /// Targets in the same order as the package's `extension.json` entrypoints.
    pub targets: Vec<String>,
}

/// One installable extension listed in an extension index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionIndexEntry {
    /// Stable extension id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Vendor string.
    pub vendor: String,
    /// Human-readable version.
    pub version: String,
    /// ABI version; must exactly equal [`crate::ABI_VERSION`].
    pub api_version: u32,
    /// Downloadable packages for different target sets.
    #[serde(default)]
    pub urls: Vec<ExtensionIndexUrl>,
    /// Host-defined capabilities.
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// Optional relative image path.
    #[serde(default)]
    pub image: Option<String>,
}

impl ExtensionIndexEntry {
    /// Validates ids, versions, URLs, hashes, targets, image path, and ABI version.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.id.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension index id must not be empty".into(),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension index name must not be empty".into(),
            ));
        }
        if self.version.trim().is_empty() {
            return Err(ManifestError::Invalid(
                "extension index version must not be empty".into(),
            ));
        }
        if self.api_version != ABI_VERSION {
            return Err(ManifestError::UnsupportedApi {
                found: self.api_version,
                expected: ABI_VERSION,
            });
        }
        if let Some(image) = &self.image {
            if !is_package_relative_path(image) {
                return Err(ManifestError::Invalid(
                    "extension index image must be a relative path".into(),
                ));
            }
        }
        for package in &self.urls {
            if package.url.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "extension index URL must not be empty".into(),
                ));
            }
            if package.hash.len() != 64 || !package.hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(ManifestError::Invalid(
                    "extension index hash must be a 64-character SHA-256 hex digest".into(),
                ));
            }
            for target in &package.targets {
                if target::canonical(target).is_none() {
                    return Err(ManifestError::Invalid(format!(
                        "unknown extension index target: {target}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Returns the first package matching a target.
    #[must_use]
    pub fn package_for_target(&self, wanted: &str) -> Option<&ExtensionIndexUrl> {
        let wanted = target::canonical(wanted)?;
        self.urls.iter().find(|package| {
            package
                .targets
                .iter()
                .filter_map(|target| target::canonical(target))
                .any(|target| target == wanted)
        })
    }
}
