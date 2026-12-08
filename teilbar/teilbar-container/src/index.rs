use teilbar_ext::serde::{Deserialize, Serialize};

use crate::manifest::{ManifestError, is_pack_relative_path};
use teilbar_ext::ABI_VERSION;
use teilbar_ext::target;

/// One downloadable pack in an extension index entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackIndexUrl {
    /// Download URL for the pack ZIP.
    pub url: String,
    /// SHA-256 of the ZIP as a hex digest.
    pub hash: String,
    /// Compressed ZIP size in bytes; `0` means unknown.
    #[serde(default)]
    pub size: u64,
    /// Targets in the same order as the pack's `pack.json` entrypoints.
    pub targets: Vec<String>,
}

/// One installable extension listed in an extension index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackIndexEntry {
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
    /// Downloadable packs for different target sets.
    #[serde(default)]
    pub urls: Vec<PackIndexUrl>,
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

impl PackIndexEntry {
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
            if !is_pack_relative_path(image) {
                return Err(ManifestError::Invalid(
                    "extension index image must be a relative path".into(),
                ));
            }
        }
        for pack in &self.urls {
            if pack.url.trim().is_empty() {
                return Err(ManifestError::Invalid(
                    "extension index URL must not be empty".into(),
                ));
            }
            if pack.hash.len() != 64 || !pack.hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(ManifestError::Invalid(
                    "extension index hash must be a 64-character SHA-256 hex digest".into(),
                ));
            }
            for target in &pack.targets {
                if target::canonical(target).is_none() {
                    return Err(ManifestError::Invalid(format!(
                        "unknown extension index target: {target}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Returns the first pack matching a target.
    #[must_use]
    pub fn pack_for_target(&self, wanted: &str) -> Option<&PackIndexUrl> {
        let wanted = target::canonical(wanted)?;
        self.urls.iter().find(|pack| {
            pack.targets
                .iter()
                .filter_map(|target| target::canonical(target))
                .any(|target| target == wanted)
        })
    }
}
