//! Extension lifecycle and the declarative pack builder.
//!
//! A pack is constructed once from a single `#[teilbar_ext_pack]` closure. The
//! builder records point definitions, typed factories, `replace` claims, and unload
//! callbacks; the three ABI phases replay that recording.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};

use crate::abi::AbiStatus;
use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;
use crate::registration::ExtensionPointDescriptor;
use crate::rpc::ErasedExtensionInstance;
use crate::state::ExtensionState;

type DeviceFactory = std::sync::Arc<dyn Fn() -> Box<dyn crate::DeviceExtension> + Send + Sync>;
type ErasedFactory =
    Box<dyn FnOnce() -> Vec<(String, Box<dyn ErasedExtensionInstance>)> + Send + 'static>;
type Cleanup = Box<dyn FnOnce() + Send + 'static>;

static PRELOADED: Mutex<Option<ExtensionPack>> = Mutex::new(None);
static LOADED: OnceLock<Arc<Extension>> = OnceLock::new();
static CLEANUPS: Mutex<Option<Vec<Cleanup>>> = Mutex::new(None);

fn take_preloaded() -> ExtensionPack {
    PRELOADED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .unwrap_or_default()
}

/// Runs the pack-construction phase once.
#[doc(hidden)]
pub fn run_preload(f: impl FnOnce(&mut ExtensionPack)) -> Result<(), AbiStatus> {
    let mut slot = PRELOADED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if slot.is_some() || LOADED.get().is_some() {
        return Err(AbiStatus::Error);
    }
    let mut builder = ExtensionPack::new();
    f(&mut builder);
    builder.finalize_declarations();
    if builder.extension.registration_error().is_some() {
        return Err(AbiStatus::Error);
    }
    *slot = Some(builder);
    Ok(())
}

/// Applies the recorded factories and publishes the loaded runtime.
#[doc(hidden)]
pub fn run_load(f: impl FnOnce(&mut ExtensionPack)) -> Result<(), AbiStatus> {
    let mut builder = take_preloaded();
    f(&mut builder);
    if builder.extension.registration_error().is_some() {
        return Err(AbiStatus::Error);
    }
    let cleanups = builder.take_cleanups();
    *CLEANUPS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cleanups);
    LOADED
        .set(builder.into_extension().into_shared())
        .map_err(|_| AbiStatus::Error)
}

/// Ensures the load phase has run and returns the initialized runtime.
#[doc(hidden)]
pub fn ensure_loaded(f: impl FnOnce(&mut ExtensionPack)) -> &'static Extension {
    LOADED
        .get_or_init(|| {
            let mut builder = take_preloaded();
            f(&mut builder);
            builder.finalize_declarations();
            let cleanups = builder.take_cleanups();
            *CLEANUPS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cleanups);
            builder.into_extension().into_shared()
        })
        .as_ref()
}

/// Runs recorded unload callbacks.
#[doc(hidden)]
pub fn run_unload() {
    let cleanups = CLEANUPS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .unwrap_or_default();
    for cleanup in cleanups {
        cleanup();
    }
}

/// Builds one declarative extension pack.
pub struct ExtensionPack {
    extension: Extension,
    points: BTreeMap<String, ExtensionPointDescriptor>,
    factories: Vec<(String, ErasedFactory)>,
    key_families: BTreeMap<String, BTreeSet<String>>,
    devices: Vec<(String, DeviceFactory)>,
    cleanups: Vec<Cleanup>,
}

impl ExtensionPack {
    /// Creates an empty pack builder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            extension: Extension::new(),
            points: BTreeMap::new(),
            factories: Vec::new(),
            key_families: BTreeMap::new(),
            devices: Vec::new(),
            cleanups: Vec::new(),
        }
    }

    /// Defines an extension point owned by this pack.
    pub fn defines<P: ExtensionPoint>(&mut self, point: P) {
        let mut ids = vec![point.target_id()];
        if let Some(family) = P::all_target_id() {
            ids.push(family);
        }
        for id in ids {
            let descriptor = ExtensionPointDescriptor {
                id,
                hash: Some(P::HASH),
                abi_version: Some(P::ABI_VERSION),
                min_count: P::MIN_COUNT,
                max_count: P::MAX_COUNT,
            };
            self.extension.register_point_descriptor(descriptor.clone());
            self.points.insert(descriptor.id.clone(), descriptor);
        }
    }

    /// Declares shared state owned by this pack.
    ///
    /// The host initializes the value from `T::default()` when no host value
    /// has already been published. Any extension can then access it through
    /// [`crate::ExtensionContext::state`].
    pub fn defines_state<T>(&mut self)
    where
        T: ExtensionState + Default,
    {
        self.extension.define_state::<T>();
    }

    /// Adds one implementation of `point` using `factory`.
    pub fn adds<P, F, I>(&mut self, point: P, factory: F)
    where
        P: ExtensionPoint,
        F: FnOnce() -> I + Send + 'static,
        I: Into<P::Instance<I>>,
        P::Instance<I>: ErasedExtensionInstance + 'static,
    {
        let id = point.target_id();
        let declared_id = P::all_target_id().unwrap_or_else(|| id.clone());
        if P::all_target_id().is_some() {
            self.defines(point);
        }
        if let Some(family) = P::all_target_id() {
            self.key_families
                .entry(family)
                .or_default()
                .insert(id.clone());
        }
        self.extension.record_add(declared_id);
        let boxed: ErasedFactory = Box::new(move || {
            let instance: P::Instance<I> = factory().into();
            vec![(id, Box::new(instance) as Box<dyn ErasedExtensionInstance>)]
        });
        let _ = point;
        self.factories
            .push((P::all_target_id().unwrap_or_default(), boxed));
    }

    /// Clears every implementation contributed by other packs on `point`.
    pub fn clears<P: ExtensionPoint>(&mut self, point: P) {
        let _ = point;
        self.extension
            .record_replace(P::all_target_id().unwrap_or_else(|| point.target_id()));
    }

    /// Declares that `point` must be available for this pack to load.
    pub fn requires<P: ExtensionPoint>(&mut self, point: P) {
        let id = P::all_target_id().unwrap_or_else(|| point.target_id());
        let _ = point;
        self.extension.record_required(id.clone());
        self.extension.record_dependency(id);
    }

    /// Clears `point` and contributes the implementation from `factory`.
    pub fn replaces<P, F, I>(&mut self, point: P, factory: F)
    where
        P: ExtensionPoint,
        F: FnOnce() -> I + Send + 'static,
        I: Into<P::Instance<I>>,
        P::Instance<I>: ErasedExtensionInstance + 'static,
    {
        self.clears(point);
        self.adds(point, factory);
    }

    /// Adds one real-time device implementation under a stable type id.
    ///
    /// The descriptor bytes are host-defined. The factory must create one
    /// independent instance per call so WASM and native hosts can give each
    /// device its own handle.
    pub fn adds_device(
        &mut self,
        type_id: impl Into<String>,
        descriptor: Vec<u8>,
        factory: impl Fn() -> Box<dyn crate::DeviceExtension> + Send + Sync + 'static,
    ) {
        let type_id = type_id.into();
        let factory: DeviceFactory = std::sync::Arc::new(factory);
        crate::device::register_device(
            type_id.clone(),
            descriptor,
            std::sync::Arc::clone(&factory),
        );
        self.devices.push((type_id, factory));
    }

    /// Registers a callback to run when the pack is unloaded.
    pub fn on_unload<F>(&mut self, cleanup: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.cleanups.push(Box::new(cleanup));
    }

    /// Installs the host call interface used by guest tasks.
    pub fn set_runtime_calls(&mut self, calls: Arc<dyn crate::RuntimeCalls>) {
        self.extension.set_runtime_calls(calls);
    }

    /// Resolves dependencies from all declarations, independent of call order.
    fn finalize_declarations(&mut self) {
        let defined: BTreeSet<&str> = self.points.keys().map(String::as_str).collect();
        let mut used = BTreeSet::new();
        used.extend(self.extension.declared_adds());
        used.extend(self.extension.declared_replaces());
        for id in used {
            if !defined.contains(id.as_str()) {
                self.extension.record_dependency(id);
            }
        }
    }

    /// Applies all recorded factories to the runtime. Called by the load phase.
    fn take_cleanups(&mut self) -> Vec<Cleanup> {
        std::mem::take(&mut self.cleanups)
    }

    /// Applies all recorded factories to the runtime. Called by the load phase.
    #[doc(hidden)]
    pub fn apply(&mut self) {
        for (family, members) in std::mem::take(&mut self.key_families) {
            for member in members {
                self.extension.register_key_family(family.clone(), member);
            }
        }
        let factories = std::mem::take(&mut self.factories);
        for (_, factory) in factories {
            for (point_id, instance) in factory() {
                self.extension.register_erased(point_id, instance);
            }
        }
        for (type_id, factory) in std::mem::take(&mut self.devices) {
            self.extension.register_device(type_id, factory());
        }
    }

    /// Builds the recorded pack into an in-process extension runtime.
    #[must_use]
    pub fn into_runtime(mut self) -> Extension {
        self.finalize_declarations();
        self.apply();
        self.extension
    }

    pub(crate) fn into_extension(self) -> Extension {
        self.extension
    }
}

impl Default for ExtensionPack {
    fn default() -> Self {
        Self::new()
    }
}

/// Context passed to `#[teilbar_ext(unload)]`.
#[doc(hidden)]
pub struct UnloadContext {
    _private: (),
}

impl UnloadContext {
    /// Creates an unload context.
    #[must_use]
    pub const fn new() -> Self {
        Self { _private: () }
    }
}

impl Default for UnloadContext {
    fn default() -> Self {
        Self::new()
    }
}
