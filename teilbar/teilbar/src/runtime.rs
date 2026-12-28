//! In-process extension runtime builder and public API.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use teilbar_ext::{
    DeviceDescriptor, Extension, ExtensionCallTrace, ExtensionCatalog, ExtensionContext,
    ExtensionPack, ExtensionPackConfig, ExtensionPlatform, ExtensionPointDescriptor, PackStatus,
    SharedDevice, StateStore,
};

use crate::error::ExtensionError;

/// Stable host extension key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExtensionKey(u64);

impl ExtensionKey {
    /// Creates an id from its numeric value.
    #[must_use]
    pub const fn from_raw(id: u64) -> Self {
        Self(id)
    }

    /// Returns the numeric id.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Configuration for an extension runtime.
#[derive(Debug, Clone, Default)]
pub struct RuntimeConfig {
    /// Accepted point ids. Empty accepts every id.
    pub point_allowlist: Vec<String>,
    /// Points owned by the application.
    pub points: Vec<ExtensionPointDescriptor>,
}

impl RuntimeConfig {
    fn allows(&self, id: &str) -> bool {
        self.point_allowlist.is_empty()
            || self.point_allowlist.iter().any(|allowed| {
                allowed == id
                    || allowed
                        .strip_suffix(".*")
                        .is_some_and(|prefix| id.starts_with(prefix))
            })
    }
}

/// One loaded extension shown to host UIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionInfo {
    /// Stable runtime key.
    pub key: ExtensionKey,
    /// Current status.
    pub status: PackStatus,
    /// Load or registration error.
    pub error: Option<String>,
}

struct Source {
    name: String,
    extension: Arc<Extension>,
    key: ExtensionKey,
}

/// Builds an extension runtime from in-process packs.
pub struct RuntimeBuilder {
    config: RuntimeConfig,
    state: StateStore,
    next_key: u64,
    sources: Vec<Source>,
}

impl RuntimeBuilder {
    /// Creates a builder with the given configuration.
    #[must_use]
    pub fn new(config: RuntimeConfig) -> Self {
        Self {
            config,
            state: StateStore::default(),
            next_key: 0,
            sources: Vec::new(),
        }
    }

    /// Publishes a value extensions can access through `ExtensionContext::state::<T>()`.
    #[must_use]
    pub fn with_state<T: teilbar_ext::ExtensionState>(self, value: T) -> Self {
        self.state.set(value);
        self
    }

    /// Returns the runtime's shared state table.
    #[must_use]
    pub fn shared_state(&self) -> &StateStore {
        &self.state
    }

    fn key(&mut self) -> ExtensionKey {
        let key = ExtensionKey::from_raw(self.next_key);
        self.next_key += 1;
        key
    }

    /// Adds an in-process extension pack.
    #[must_use]
    pub fn add_internal(
        mut self,
        config: ExtensionPackConfig,
        build: impl FnOnce(&mut ExtensionPack),
    ) -> Self {
        let mut pack = ExtensionPack::new();
        build(&mut pack);
        let key = self.key();
        self.sources.push(Source {
            name: config.name.to_owned(),
            extension: Arc::new(pack.into_runtime()),
            key,
        });
        self
    }

    /// Builds the runtime, merges catalogs, and validates declarations.
    ///
    /// # Errors
    ///
    /// Returns an error when points are duplicated, disallowed, missing, or
    /// outside their declared cardinality.
    pub fn build(mut self) -> Result<Runtime, ExtensionError> {
        self.sources
            .sort_by(|left, right| left.name.cmp(&right.name));
        let mut points: BTreeMap<String, ExtensionPointDescriptor> = self
            .config
            .points
            .iter()
            .cloned()
            .map(|point| (point.id.clone(), point))
            .collect();
        let mut errors = Vec::new();
        for source in &self.sources {
            for point in source.extension.points() {
                if !self.config.allows(&point.id) {
                    errors.push(format!("point {} is not allowed by the runtime", point.id));
                    continue;
                }
                if points.insert(point.id.clone(), point.clone()).is_some() {
                    errors.push(format!("point {} was defined more than once", point.id));
                }
            }
        }
        if !errors.is_empty() {
            return Err(ExtensionError::Abi(errors.join("; ")));
        }

        let root = ExtensionCatalog::new();
        for source in &self.sources {
            for replaced in source.extension.declared_replaces() {
                root.remove_point(&replaced);
            }
            root.merge_from(&source.extension.catalog());
            source.extension.initialize_states(&self.state);
        }

        let mut covers = BTreeSet::new();
        for source in &self.sources {
            covers.extend(source.extension.declared_required());
            covers.extend(source.extension.declared_dependencies());
        }
        for point in covers {
            if root.count(&point) == 0 && !points.contains_key(&point) {
                errors.push(format!(
                    "extension point {point} is required but was not registered"
                ));
            }
        }
        for (id, descriptor) in &points {
            let count = u32::try_from(root.count(id)).unwrap_or(u32::MAX);
            if count < descriptor.min_count || descriptor.max_count.is_some_and(|max| count > max) {
                errors.push(format!(
                    "extension point {id} accepts {} to {} implementations, found {count}",
                    descriptor.min_count,
                    descriptor
                        .max_count
                        .map_or_else(|| "any".to_owned(), |max| max.to_string()),
                ));
            }
        }
        if !errors.is_empty() {
            return Err(ExtensionError::Abi(errors.join("; ")));
        }

        let mut devices: BTreeMap<String, SharedDevice> = BTreeMap::new();
        let mut infos = Vec::new();
        let mut extensions = Vec::new();
        for source in &self.sources {
            for DeviceDescriptor {
                type_id,
                descriptor,
            } in source.extension.device_descriptors()
            {
                match devices.entry(type_id) {
                    Entry::Occupied(entry) => {
                        errors.push(format!(
                            "device type {} was registered more than once",
                            entry.key()
                        ));
                    }
                    Entry::Vacant(entry) => {
                        if let Some(device) = source.extension.device_instance(entry.key()) {
                            let _ = descriptor;
                            entry.insert(device);
                        }
                    }
                }
            }
            infos.push(ExtensionInfo {
                key: source.key,
                status: PackStatus::Loaded,
                error: None,
            });
            extensions.push((
                source.key,
                source.name.clone(),
                Arc::clone(&source.extension),
            ));
        }
        if !errors.is_empty() {
            return Err(ExtensionError::Abi(errors.join("; ")));
        }

        Ok(Runtime {
            catalog: Arc::new(root),
            state: self.state,
            extensions: extensions.into_iter().collect(),
            infos,
            points: points.into_values().collect(),
            devices,
            trace: Arc::new(ExtensionCallTrace::default()),
        })
    }
}

/// A fully loaded extension runtime.
pub struct Runtime {
    catalog: Arc<ExtensionCatalog>,
    state: StateStore,
    extensions: Vec<(ExtensionKey, String, Arc<Extension>)>,
    infos: Vec<ExtensionInfo>,
    points: Vec<ExtensionPointDescriptor>,
    devices: BTreeMap<String, SharedDevice>,
    trace: Arc<ExtensionCallTrace>,
}

impl Runtime {
    /// Creates a builder.
    #[must_use]
    pub fn builder(config: RuntimeConfig) -> RuntimeBuilder {
        RuntimeBuilder::new(config)
    }

    /// Returns one info entry per loaded extension.
    #[must_use]
    pub fn infos(&self) -> &[ExtensionInfo] {
        &self.infos
    }

    /// Returns the packed extension names and keys.
    #[must_use]
    pub fn extensions(&self) -> &[(ExtensionKey, String, Arc<Extension>)] {
        &self.extensions
    }

    /// Returns the merged point table.
    #[must_use]
    pub fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.points.clone()
    }

    /// Returns the state table shared with extensions.
    #[must_use]
    pub fn shared_state(&self) -> &StateStore {
        &self.state
    }

    /// Creates a root context for calling extensions from host code.
    #[must_use]
    pub fn context(&self) -> ExtensionContext {
        ExtensionContext::new(
            Arc::clone(&self.catalog),
            self.state.clone(),
            ExtensionPlatform::current(),
            Some(Arc::clone(&self.trace)),
        )
    }

    /// Returns the shared per-frame extension call trace.
    #[must_use]
    pub fn call_trace(&self) -> Arc<ExtensionCallTrace> {
        Arc::clone(&self.trace)
    }

    /// Returns all registered real-time device descriptors.
    #[must_use]
    pub fn devices(&self) -> Vec<DeviceDescriptor> {
        self.extensions
            .iter()
            .flat_map(|(_, _, extension)| extension.device_descriptors())
            .collect()
    }

    /// Returns one device instance by stable type id.
    #[must_use]
    pub fn device_instance(&self, type_id: &str) -> Option<SharedDevice> {
        self.devices.get(type_id).cloned()
    }
}
