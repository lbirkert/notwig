//! In-process extension runtime shared by declarative packs.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::catalog::{CatalogEntry, CatalogEntrySnapshot, ExtensionCatalog};
use crate::extension_point::ExtensionPoint;
use crate::registration::{ExtensionPointDescriptor, TypedInterfaceDescriptor};
use crate::rpc::RegistrationError;
use crate::state::{ExtensionState, StateStore};

type StateFactory = Arc<dyn Fn() -> Box<dyn Any + Send + Sync> + Send + Sync>;
type DeviceFactory = Arc<dyn Fn() -> Box<dyn crate::DeviceExtension> + Send + Sync>;
type Cleanup = Box<dyn FnOnce() + Send + 'static>;

/// One in-process extension pack runtime.
pub struct Extension {
    catalog: Arc<ExtensionCatalog>,
    extension_points: BTreeMap<String, ExtensionPointDescriptor>,
    add_points: BTreeSet<String>,
    replace_points: BTreeSet<String>,
    required_points: BTreeSet<String>,
    dependencies: BTreeSet<String>,
    devices: Mutex<crate::DeviceTable>,
    device_factories: Vec<(String, DeviceFactory)>,
    states: BTreeMap<String, StateFactory>,
    cleanups: Mutex<Vec<Cleanup>>,
    next_implementation: AtomicU64,
}

impl Extension {
    /// Creates an empty extension runtime.
    #[must_use]
    pub fn new() -> Self {
        Self {
            catalog: Arc::new(ExtensionCatalog::new()),
            extension_points: BTreeMap::new(),
            add_points: BTreeSet::new(),
            replace_points: BTreeSet::new(),
            required_points: BTreeSet::new(),
            dependencies: BTreeSet::new(),
            devices: Mutex::new(BTreeMap::new()),
            device_factories: Vec::new(),
            states: BTreeMap::new(),
            cleanups: Mutex::new(Vec::new()),
            next_implementation: AtomicU64::new(0),
        }
    }

    /// Wraps this runtime in an `Arc`.
    #[must_use]
    pub fn into_shared(self) -> Arc<Self> {
        Arc::new(self)
    }

    /// Returns the catalog of direct trait implementations.
    #[must_use]
    pub fn catalog(&self) -> Arc<ExtensionCatalog> {
        Arc::clone(&self.catalog)
    }

    /// Declares one shared state value owned by this pack.
    pub fn define_state<T>(&mut self)
    where
        T: ExtensionState + Default,
    {
        self.states
            .entry(T::state_id().to_owned())
            .or_insert_with(|| Arc::new(|| Box::new(T::default()) as Box<dyn Any + Send + Sync>));
    }

    /// Inserts declared defaults into a host store without replacing host values.
    pub fn initialize_states(&self, store: &StateStore) {
        for (id, factory) in &self.states {
            if !store.contains_id(id) {
                store.insert_erased(id.clone(), factory());
            }
        }
    }

    /// Registers one typed implementation on `point`.
    pub fn register_extension<P>(
        &mut self,
        point: P,
        implementation: Arc<P::Interface>,
    ) -> Result<(), RegistrationError>
    where
        P: ExtensionPoint,
    {
        let index = self.next_implementation.fetch_add(1, Ordering::Relaxed) + 1;
        let implementation_id = format!("{}#{index}", std::any::type_name::<P::Interface>());
        self.register_extension_with_id(point, implementation_id, implementation)
    }

    /// Registers one typed implementation under an explicit stable id.
    pub fn register_extension_with_id<P>(
        &mut self,
        point: P,
        implementation_id: impl Into<String>,
        implementation: Arc<P::Interface>,
    ) -> Result<(), RegistrationError>
    where
        P: ExtensionPoint,
    {
        let implementation_id = implementation_id.into();
        self.register_interface(point, implementation_id, implementation)
    }

    fn register_interface<P: ExtensionPoint>(
        &mut self,
        point: P,
        implementation_id: String,
        implementation: Arc<P::Interface>,
    ) -> Result<(), RegistrationError> {
        let point_id = point.target_id();
        if P::all_target_id().is_some() && self.catalog.count(&point_id) > 0 {
            return Err(RegistrationError::new(format!(
                "duplicate extension key on {point_id}"
            )));
        }
        let families = P::all_target_id().into_iter().collect();
        self.catalog.add_erased(CatalogEntry {
            point_id,
            declared_point_id: P::id(),
            implementation_id,
            hash: P::HASH,
            abi_version: P::ABI_VERSION,
            families,
            owner_key: None,
            owner_id: String::new(),
            owner_name: String::new(),
            interface: Arc::new(implementation),
        });
        Ok(())
    }

    /// Records a point descriptor declared during pack construction.
    pub(crate) fn register_point_descriptor(&mut self, descriptor: ExtensionPointDescriptor) {
        self.extension_points
            .insert(descriptor.id.clone(), descriptor);
    }

    /// Returns the point descriptors declared by this pack.
    #[must_use]
    pub fn points(&self) -> Vec<ExtensionPointDescriptor> {
        self.extension_points.values().cloned().collect()
    }

    /// Returns typed interface descriptors registered by this pack.
    #[must_use]
    pub fn typed_registrations(&self) -> Vec<TypedInterfaceDescriptor> {
        self.catalog
            .entries()
            .into_iter()
            .map(|entry| {
                let CatalogEntrySnapshot {
                    point_id,
                    implementation_id,
                    hash,
                    abi_version,
                    families,
                    declared_point_id: _,
                    owner_key: _,
                    owner_id: _,
                    owner_name: _,
                } = entry;
                TypedInterfaceDescriptor {
                    point: point_id,
                    implementation_id,
                    hash,
                    abi_version,
                    families,
                }
            })
            .collect()
    }

    pub(crate) fn record_add(&mut self, point: String) {
        self.add_points.insert(point);
    }

    pub(crate) fn record_replace(&mut self, point: String) {
        self.replace_points.insert(point);
    }

    pub(crate) fn record_required(&mut self, point: String) {
        self.required_points.insert(point);
    }

    pub(crate) fn record_dependency(&mut self, point: String) {
        self.dependencies.insert(point);
    }

    #[must_use]
    pub fn declared_adds(&self) -> BTreeSet<String> {
        self.add_points.clone()
    }

    #[must_use]
    pub fn declared_replaces(&self) -> BTreeSet<String> {
        self.replace_points.clone()
    }

    #[must_use]
    pub fn declared_required(&self) -> BTreeSet<String> {
        self.required_points.clone()
    }

    #[must_use]
    pub fn declared_dependencies(&self) -> BTreeSet<String> {
        self.dependencies.clone()
    }

    /// Registers one real-time device factory.
    pub fn register_device(&self, type_id: String, factory: DeviceFactory) {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(type_id, Arc::new(Mutex::new(factory())));
    }

    pub(crate) fn add_device_factory(&mut self, type_id: String, factory: DeviceFactory) {
        self.device_factories.push((type_id, factory));
    }

    pub(crate) fn apply_devices(&mut self) {
        for (type_id, factory) in std::mem::take(&mut self.device_factories) {
            self.register_device(type_id, factory);
        }
    }

    /// Registers a callback to run when this extension is dropped.
    pub fn add_cleanup(&mut self, cleanup: Cleanup) {
        self.cleanups
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(cleanup);
    }

    /// Returns descriptors for all devices contributed by this pack.
    #[must_use]
    pub fn device_descriptors(&self) -> Vec<crate::DeviceDescriptor> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|(type_id, device)| crate::DeviceDescriptor {
                type_id: type_id.clone(),
                descriptor: device
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .descriptor(),
            })
            .collect()
    }

    /// Returns a device instance by stable type id.
    #[must_use]
    pub fn device_instance(&self, type_id: &str) -> Option<crate::SharedDevice> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(type_id)
            .cloned()
    }
}

impl Default for Extension {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Extension {
    fn drop(&mut self) {
        let cleanups = std::mem::take(
            &mut *self
                .cleanups
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        for cleanup in cleanups {
            cleanup();
        }
    }
}
