use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::status::ExtensionSettings;

/// Current persisted extension-config schema version.
pub const CONFIG_VERSION: u32 = 1;

/// Persisted extension index list and per-extension settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionConfig {
    /// Schema version; configs newer than [`CONFIG_VERSION`] are rejected.
    #[serde(default = "default_version")]
    pub version: u32,
    /// Extension index URLs.
    #[serde(default)]
    pub indexes: Vec<String>,
    /// Per-extension settings keyed by extension id.
    #[serde(default)]
    pub settings: BTreeMap<String, ExtensionSettings>,
}

const fn default_version() -> u32 {
    CONFIG_VERSION
}

impl Default for ExtensionConfig {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            indexes: Vec::new(),
            settings: BTreeMap::new(),
        }
    }
}

impl ExtensionConfig {
    /// Parses JSON config text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        if let Ok(config) = serde_json::from_str::<Self>(text) {
            if config.version <= CONFIG_VERSION {
                return Ok(config);
            }
            return Err(format!(
                "unsupported extension config version {}",
                config.version
            ));
        }
        if let Ok(settings) = serde_json::from_str::<BTreeMap<String, ExtensionSettings>>(text) {
            return Ok(Self {
                settings,
                ..Self::default()
            });
        }
        Err("invalid extension config".into())
    }

    /// Serializes this config as pretty-printed JSON.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self)
            .map_err(|error| format!("encode extension config: {error}"))
    }

    /// Returns `false` only when the extension has an explicit disabled
    /// setting. Extensions without a stored setting are enabled by default.
    #[must_use]
    pub fn is_enabled(&self, id: &str) -> bool {
        is_enabled(&self.settings, id)
    }
}

/// Returns `false` only when `settings` explicitly disables `id`.
#[must_use]
pub fn is_enabled(settings: &BTreeMap<String, ExtensionSettings>, id: &str) -> bool {
    settings.get(id).is_none_or(|settings| settings.enabled)
}
