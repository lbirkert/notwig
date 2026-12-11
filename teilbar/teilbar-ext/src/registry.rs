//! Host-side typed extension registry.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::extension_point::ExtensionPoint;

/// Failure returned by typed registry operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RegistryError {
    /// The point has no registered implementations.
    #[error("extension point {point} has no active implementation")]
    Missing {
        /// Point id.
        point: String,
    },
    /// The point requires exactly one implementation but has a different count.
    #[error("extension point {point} requires exactly one active implementation, found {count}")]
    Cardinality {
        /// Point id.
        point: String,
        /// Number of active implementations.
        count: usize,
    },
    /// A point id was queried with a different interface type.
    #[error("extension point {point} was registered with a different interface")]
    Interface {
        /// Point id.
        point: String,
    },
    /// A single-cardinality point already has an active implementation.
    #[error("extension point {point} already has an active implementation")]
    AlreadyActive {
        /// Point id.
        point: String,
    },
}

struct PointEntries<T: ?Sized + 'static> {
    implementations: BTreeMap<String, Arc<T>>,
}

impl<T: ?Sized + 'static> Default for PointEntries<T> {
    fn default() -> Self {
        Self {
            implementations: BTreeMap::new(),
        }
    }
}

/// Typed registry for core and in-process extension implementations.
#[derive(Default)]
pub struct CoreExtensionRegistry {
    points: BTreeMap<String, Box<dyn Any>>,
    active: BTreeMap<String, String>,
}

impl CoreExtensionRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an implementation without changing the active single point,
    /// unless the point has no active implementation yet.
    pub fn register<P: ExtensionPoint, T: ?Sized + 'static>(
        &mut self,
        _point: P,
        implementation_id: impl Into<String>,
        value: Arc<T>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        let entries = self.entries_mut::<T>(P::id().as_str())?;
        entries.implementations.insert(id.clone(), value);
        if P::MAX_COUNT == Some(1) && !self.active.contains_key(P::id().as_str()) {
            self.active.insert(P::id(), id);
        }
        Ok(())
    }

    /// Replaces an implementation and makes it active for single points.
    pub fn replace<P: ExtensionPoint, T: ?Sized + 'static>(
        &mut self,
        _point: P,
        implementation_id: impl Into<String>,
        value: Arc<T>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        self.entries_mut::<T>(P::id().as_str())?
            .implementations
            .insert(id.clone(), value);
        if P::MAX_COUNT == Some(1) {
            self.active.insert(P::id(), id);
        }
        Ok(())
    }

    /// Selects the active implementation for a single point.
    pub fn set_active<P: ExtensionPoint, T: ?Sized + 'static>(
        &mut self,
        _point: P,
        implementation_id: impl Into<String>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        let entries = self.entries::<T>(P::id().as_str())?;
        if !entries.implementations.contains_key(&id) {
            return Err(RegistryError::Missing { point: P::id() });
        }
        self.active.insert(P::id(), id);
        Ok(())
    }

    /// Returns all active implementations for a point.
    #[must_use]
    pub fn get_extensions<P: ExtensionPoint, T: ?Sized + 'static>(&self, point: P) -> Vec<Arc<T>> {
        self.try_get_extensions(point).unwrap_or_default()
    }

    /// Returns all active implementations for a point.
    pub fn try_get_extensions<P: ExtensionPoint, T: ?Sized + 'static>(
        &self,
        _point: P,
    ) -> Result<Vec<Arc<T>>, RegistryError> {
        let entries = self.entries::<T>(P::id().as_str())?;
        if P::MAX_COUNT == Some(1) {
            let Some(active) = self.active.get(P::id().as_str()) else {
                return Ok(Vec::new());
            };
            Ok(entries
                .implementations
                .get(active)
                .cloned()
                .into_iter()
                .collect())
        } else {
            Ok(entries.implementations.values().cloned().collect())
        }
    }

    /// Returns the single active implementation for a point.
    ///
    /// # Panics
    ///
    /// Panics when the point has zero or more than one active implementation.
    #[must_use]
    pub fn get_extension<P: ExtensionPoint, T: ?Sized + 'static>(&self, point: P) -> Arc<T> {
        match self.try_get_extension(point) {
            Ok(extension) => extension,
            Err(error) => panic!("{error}"),
        }
    }

    /// Returns the single active implementation for a point.
    pub fn try_get_extension<P: ExtensionPoint, T: ?Sized + 'static>(
        &self,
        point: P,
    ) -> Result<Arc<T>, RegistryError> {
        let values = self.try_get_extensions(point)?;
        if values.len() == 1 {
            Ok(values.into_iter().next().expect("length checked"))
        } else if values.is_empty() {
            Err(RegistryError::Missing { point: P::id() })
        } else {
            Err(RegistryError::Cardinality {
                point: P::id(),
                count: values.len(),
            })
        }
    }

    fn entries<T: ?Sized + 'static>(&self, point: &str) -> Result<&PointEntries<T>, RegistryError> {
        self.points
            .get(point)
            .and_then(|entries| entries.downcast_ref::<PointEntries<T>>())
            .ok_or_else(|| RegistryError::Interface {
                point: point.to_owned(),
            })
    }

    fn entries_mut<T: ?Sized + 'static>(
        &mut self,
        point: &str,
    ) -> Result<&mut PointEntries<T>, RegistryError> {
        if !self.points.contains_key(point) {
            self.points
                .insert(point.to_owned(), Box::new(PointEntries::<T>::default()));
        }
        self.points
            .get_mut(point)
            .and_then(|entries| entries.downcast_mut::<PointEntries<T>>())
            .ok_or_else(|| RegistryError::Interface {
                point: point.to_owned(),
            })
    }
}
/// Context passed to typed extension interface methods.
///
/// It is a borrowed view of the active host registry and can resolve other
/// extension points without retaining registry locks.
pub struct RegistryContext<'a> {
    registry: Option<&'a CoreExtensionRegistry>,
    transport: Option<crate::SharedRpcTransport>,
    generation: u64,
    task: Option<crate::ExtensionContext>,
}

impl<'a> RegistryContext<'a> {
    /// Creates a context over one registry snapshot.
    #[must_use]
    pub fn new(registry: &'a CoreExtensionRegistry) -> Self {
        Self {
            registry: Some(registry),
            transport: None,
            generation: 0,
            task: None,
        }
    }

    /// Creates a context with a transport but no host registry.
    ///
    /// Guest runtime dispatch uses this when it only needs to build outbound
    /// handles.
    #[must_use]
    pub fn with_transport(transport: crate::SharedRpcTransport, generation: u64) -> Self {
        Self {
            registry: None,
            transport: Some(transport),
            generation,
            task: None,
        }
    }

    /// Creates a context with no host registry or transport.
    ///
    /// Host-driven typed calls use this when the extension has no outbound
    /// transport yet; implementations that call other points will fail.
    #[must_use]
    pub fn empty(generation: u64) -> Self {
        Self {
            registry: None,
            transport: None,
            generation,
            task: None,
        }
    }

    /// Creates a context that can also build generated handles.
    #[must_use]
    pub fn with_scheduler(
        registry: &'a CoreExtensionRegistry,
        transport: crate::SharedRpcTransport,
        generation: u64,
    ) -> Self {
        Self {
            registry: Some(registry),
            transport: Some(transport),
            generation,
            task: None,
        }
    }

    /// Attaches the current task context.
    #[must_use]
    pub fn with_task(mut self, task: crate::ExtensionContext) -> Self {
        self.task = Some(task);
        self
    }

    /// Returns the current task context, when one is attached.
    #[must_use]
    pub fn task_cx(&self) -> Option<crate::ExtensionContext> {
        self.task.clone()
    }

    /// Creates the generated handle for a single-provider point.
    ///
    /// # Panics
    ///
    /// Panics when the context was created without a scheduler.
    #[must_use]
    pub fn get_extension_handle<P: ExtensionPoint>(&self, point: P) -> P::Handle {
        let transport = self
            .transport
            .clone()
            .expect("RegistryContext has no scheduler");
        let _ = point;
        P::create_handle(
            transport,
            crate::RemoteTarget::new(P::id(), self.generation),
        )
    }

    /// Returns all active implementations for a point.
    #[must_use]
    pub fn get_extensions<P: ExtensionPoint, T: ?Sized + 'static>(&self, point: P) -> Vec<Arc<T>> {
        self.registry
            .map_or_else(Vec::new, |registry| registry.get_extensions(point))
    }

    /// Returns the single active implementation for a point.
    ///
    /// # Panics
    ///
    /// Panics when the context has no registry or when zero or more than one
    /// implementation is active.
    #[must_use]
    pub fn get_extension<P: ExtensionPoint, T: ?Sized + 'static>(&self, point: P) -> Arc<T> {
        self.registry
            .expect("RegistryContext has no registry")
            .get_extension(point)
    }

    /// Returns the single active implementation for a point.
    pub fn try_get_extension<P: ExtensionPoint, T: ?Sized + 'static>(
        &self,
        point: P,
    ) -> Result<Arc<T>, RegistryError> {
        let Some(registry) = self.registry else {
            return Err(RegistryError::Missing { point: P::id() });
        };
        registry.try_get_extension(point)
    }
}

impl CoreExtensionRegistry {
    /// Registers one instance on a single-cardinality point.
    ///
    /// The implementation id is the point id. Use [`Self::register`] for
    /// many-cardinality points or explicit implementation ids.
    pub fn register_extension<P: ExtensionPoint, T: ?Sized + 'static>(
        &mut self,
        point: P,
        instance: Arc<T>,
    ) -> Result<(), RegistryError> {
        if P::MAX_COUNT != Some(1) {
            return Err(RegistryError::Cardinality {
                point: P::id(),
                count: 1,
            });
        }
        self.replace(point, P::id(), instance)
    }
}
