//! Declarative extension pack builder for in-process extensions.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;
use crate::registration::ExtensionPointDescriptor;
use crate::state::ExtensionState;

type DeviceFactory = Arc<dyn Fn() -> Box<dyn crate::DeviceExtension> + Send + Sync>;
type Factory = Box<dyn FnOnce(&mut Extension) + Send + 'static>;

/// Builds one declarative extension pack.
pub struct ExtensionPack {
    extension: Extension,
    points: Vec<ExtensionPointDescriptor>,
    factories: Vec<Factory>,
}

impl ExtensionPack {
    /// Creates an empty pack builder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            extension: Extension::new(),
            points: Vec::new(),
            factories: Vec::new(),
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
            self.points.push(descriptor);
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
        P: ExtensionPoint + 'static,
        F: FnOnce() -> I + Send + 'static,
        I: Into<P::Instance<I>>,
        P::Instance<I>: Into<P::Handle> + 'static,
    {
        let target = point.target_id();
        let declared = P::all_target_id().unwrap_or_else(|| target.clone());
        if P::all_target_id().is_some() {
            self.defines(point);
        }
        self.extension.record_add(declared);
        self.factories
            .push(Box::new(move |extension: &mut Extension| {
                let _ = extension.register_extension_with_id(point, target, factory());
            }));
    }

    /// Clears every implementation contributed by other packs on `point`.
    pub fn clears<P: ExtensionPoint>(&mut self, point: P) {
        self.extension
            .record_replace(P::all_target_id().unwrap_or_else(|| point.target_id()));
    }

    /// Declares that `point` must be available for this pack to load.
    pub fn requires<P: ExtensionPoint>(&mut self, point: P) {
        let id = P::all_target_id().unwrap_or_else(|| point.target_id());
        self.extension.record_required(id.clone());
        self.extension.record_dependency(id);
    }

    /// Clears `point` and contributes the implementation from `factory`.
    pub fn replaces<P, F, I>(&mut self, point: P, factory: F)
    where
        P: ExtensionPoint + 'static,
        F: FnOnce() -> I + Send + 'static,
        I: Into<P::Instance<I>>,
        P::Instance<I>: Into<P::Handle> + 'static,
    {
        self.clears(point);
        self.adds(point, factory);
    }

    /// Adds one real-time device implementation under a stable type id.
    ///
    /// The descriptor bytes are host-defined. The factory must create one
    /// independent instance per call.
    pub fn adds_device(
        &mut self,
        type_id: impl Into<String>,
        _descriptor: Vec<u8>,
        factory: impl Fn() -> Box<dyn crate::DeviceExtension> + Send + Sync + 'static,
    ) {
        let type_id = type_id.into();
        let factory: DeviceFactory = Arc::new(factory);
        self.extension
            .add_device_factory(type_id, Arc::new(move || factory()));
    }

    /// Registers a callback to run when the pack is unloaded.
    pub fn on_unload<F>(&mut self, cleanup: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.extension.add_cleanup(Box::new(cleanup));
    }

    /// Resolves dependencies from all declarations, independent of call order.
    fn finalize_declarations(&mut self) {
        let defined: BTreeSet<&str> = self
            .points
            .iter()
            .map(|descriptor| descriptor.id.as_str())
            .collect();
        let mut used = self.extension.declared_adds();
        used.extend(self.extension.declared_replaces());
        for id in used {
            if !defined.contains(id.as_str()) {
                self.extension.record_dependency(id);
            }
        }
    }

    /// Applies all recorded factories to the runtime.
    #[doc(hidden)]
    pub fn apply(&mut self) {
        self.extension.apply_devices();
        let factories = std::mem::take(&mut self.factories);
        for factory in factories {
            factory(&mut self.extension);
        }
    }

    /// Builds the recorded pack into an in-process extension runtime.
    #[must_use]
    pub fn into_runtime(mut self) -> Extension {
        self.finalize_declarations();
        self.apply();
        self.extension
    }
}

impl Default for ExtensionPack {
    fn default() -> Self {
        Self::new()
    }
}
