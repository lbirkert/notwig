use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::plugins::types::{PluginDescriptor, PluginError};

/// Persisted scan result for one plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanRecord {
    /// Last descriptor seen for the plugin.
    pub descriptor: PluginDescriptor,
    /// Whether repeated load failures blacklisted the plugin.
    pub blacklisted: bool,
    /// Number of consecutive load failures recorded.
    pub failures: u32,
    /// Last load error, for diagnostics.
    pub last_error: Option<String>,
}

/// Cache format version. Bump when scan metadata semantics change so old
/// descriptors are not reused with stale categories or capabilities.
const SCHEMA_VERSION: u32 = 2;

/// Best-effort plugin scan cache keyed by descriptor type id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginCache {
    #[serde(default)]
    version: u32,
    records: BTreeMap<String, ScanRecord>,
}

impl Default for PluginCache {
    fn default() -> Self {
        Self {
            version: SCHEMA_VERSION,
            records: BTreeMap::new(),
        }
    }
}

impl PluginCache {
    /// Load a cache from `path`, returning an empty cache when it is absent or
    /// was written by an incompatible descriptor schema.
    pub fn load(path: &Path) -> Result<Self, PluginError> {
        match std::fs::read_to_string(path) {
            Ok(contents) => {
                let cache: Self = serde_json::from_str(&contents)
                    .map_err(|err| PluginError::Scan(format!("invalid plugin cache: {err}")))?;
                Ok(if cache.version == SCHEMA_VERSION {
                    cache
                } else {
                    Self::default()
                })
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(PluginError::Io(err.to_string())),
        }
    }

    /// Write the cache to `path`, creating parent directories as needed.
    pub fn save(&self, path: &Path) -> Result<(), PluginError> {
        let contents = serde_json::to_string_pretty(self)
            .map_err(|err| PluginError::Scan(format!("serialize plugin cache: {err}")))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| PluginError::Io(err.to_string()))?;
        }
        std::fs::write(path, contents).map_err(|err| PluginError::Io(err.to_string()))
    }

    /// Insert or replace the record for `descriptor` with a clean state.
    pub fn record(&mut self, descriptor: PluginDescriptor) {
        let key = descriptor.type_id.clone();
        self.records.insert(
            key,
            ScanRecord {
                descriptor,
                blacklisted: false,
                failures: 0,
                last_error: None,
            },
        );
    }

    /// Record a load failure, blacklisting the plugin after three failures.
    pub fn record_failure(&mut self, type_id: &str, error: &str) {
        if let Some(record) = self.records.get_mut(type_id) {
            record.failures = record.failures.saturating_add(1);
            record.last_error = Some(error.to_owned());
            if record.failures >= 3 {
                record.blacklisted = true;
            }
        }
    }

    /// Whether the plugin with `type_id` is currently blacklisted.
    #[must_use]
    pub fn is_blacklisted(&self, type_id: &str) -> bool {
        self.records
            .get(type_id)
            .is_some_and(|record| record.blacklisted)
    }

    /// Return the descriptors of all non-blacklisted plugins.
    #[must_use]
    pub fn descriptors(&self) -> Vec<PluginDescriptor> {
        self.records
            .values()
            .filter(|record| !record.blacklisted)
            .map(|record| record.descriptor.clone())
            .collect()
    }

    /// Borrow every record, including blacklisted plugins.
    #[must_use]
    pub fn records(&self) -> &BTreeMap<String, ScanRecord> {
        &self.records
    }

    /// Clear every blacklist flag and failure count without forgetting the
    /// plugin descriptors.
    pub fn clear_blacklist(&mut self) {
        for record in self.records.values_mut() {
            record.blacklisted = false;
            record.failures = 0;
        }
    }
}
