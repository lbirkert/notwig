//! Host-side typed extension registry.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::extension_point::{Cardinality, ExtensionPoint};

/// Failure returned by typed registry operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RegistryError {
    /// The point has no registered implementations.
    #[error("extension point {point} has no active implementation")]
    Missing {
        /// Point id.
        point: &'static str,
    },
    /// The point requires exactly one implementation but has a different count.
    #[error("extension point {point} requires exactly one active implementation, found {count}")]
    Cardinality {
        /// Point id.
        point: &'static str,
        /// Number of active implementations.
        count: usize,
    },
    /// A point id was queried with a different interface type.
    #[error("extension point {point} was registered with a different interface")]
    Interface {
        /// Point id.
        point: &'static str,
    },
    /// A single-cardinality point already has an active implementation.
    #[error("extension point {point} already has an active implementation")]
    AlreadyActive {
        /// Point id.
        point: &'static str,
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
    points: BTreeMap<&'static str, Box<dyn Any>>,
    active: BTreeMap<&'static str, String>,
}

impl CoreExtensionRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an implementation without changing the active single point,
    /// unless the point has no active implementation yet.
    pub fn register<T: ?Sized + 'static>(
        &mut self,
        point: ExtensionPoint<T>,
        implementation_id: impl Into<String>,
        value: Arc<T>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        let entries = self.entries_mut::<T>(point.id())?;
        entries.implementations.insert(id.clone(), value);
        if point.cardinality() == Cardinality::Single && !self.active.contains_key(point.id()) {
            self.active.insert(point.id(), id);
        }
        Ok(())
    }

    /// Replaces an implementation and makes it active for single points.
    pub fn replace<T: ?Sized + 'static>(
        &mut self,
        point: ExtensionPoint<T>,
        implementation_id: impl Into<String>,
        value: Arc<T>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        self.entries_mut::<T>(point.id())?
            .implementations
            .insert(id.clone(), value);
        if point.cardinality() == Cardinality::Single {
            self.active.insert(point.id(), id);
        }
        Ok(())
    }

    /// Selects the active implementation for a single point.
    pub fn set_active<T: ?Sized + 'static>(
        &mut self,
        point: ExtensionPoint<T>,
        implementation_id: impl Into<String>,
    ) -> Result<(), RegistryError> {
        let id = implementation_id.into();
        let entries = self.entries::<T>(point.id())?;
        if !entries.implementations.contains_key(&id) {
            return Err(RegistryError::Missing { point: point.id() });
        }
        self.active.insert(point.id(), id);
        Ok(())
    }

    /// Returns all active implementations for a point.
    #[must_use]
    pub fn get_extensions<T: ?Sized + 'static>(&self, point: ExtensionPoint<T>) -> Vec<Arc<T>> {
        self.try_get_extensions(point).unwrap_or_default()
    }

    /// Returns all active implementations for a point.
    pub fn try_get_extensions<T: ?Sized + 'static>(
        &self,
        point: ExtensionPoint<T>,
    ) -> Result<Vec<Arc<T>>, RegistryError> {
        let entries = self.entries::<T>(point.id())?;
        match point.cardinality() {
            Cardinality::Many => Ok(entries.implementations.values().cloned().collect()),
            Cardinality::Single => {
                let Some(active) = self.active.get(point.id()) else {
                    return Ok(Vec::new());
                };
                Ok(entries
                    .implementations
                    .get(active)
                    .cloned()
                    .into_iter()
                    .collect())
            }
        }
    }

    /// Returns the single active implementation for a point.
    ///
    /// # Panics
    ///
    /// Panics when the point has zero or more than one active implementation.
    #[must_use]
    pub fn get_extension<T: ?Sized + 'static>(&self, point: ExtensionPoint<T>) -> Arc<T> {
        match self.try_get_extension(point) {
            Ok(extension) => extension,
            Err(error) => panic!("{error}"),
        }
    }

    /// Returns the single active implementation for a point.
    pub fn try_get_extension<T: ?Sized + 'static>(
        &self,
        point: ExtensionPoint<T>,
    ) -> Result<Arc<T>, RegistryError> {
        let values = self.try_get_extensions(point)?;
        if values.len() == 1 {
            Ok(values.into_iter().next().expect("length checked"))
        } else if values.is_empty() {
            Err(RegistryError::Missing { point: point.id() })
        } else {
            Err(RegistryError::Cardinality {
                point: point.id(),
                count: values.len(),
            })
        }
    }

    fn entries<T: ?Sized + 'static>(
        &self,
        point: &'static str,
    ) -> Result<&PointEntries<T>, RegistryError> {
        self.points
            .get(point)
            .and_then(|entries| entries.downcast_ref::<PointEntries<T>>())
            .ok_or(RegistryError::Interface { point })
    }

    fn entries_mut<T: ?Sized + 'static>(
        &mut self,
        point: &'static str,
    ) -> Result<&mut PointEntries<T>, RegistryError> {
        if !self.points.contains_key(point) {
            self.points
                .insert(point, Box::new(PointEntries::<T>::default()));
        }
        self.points
            .get_mut(point)
            .and_then(|entries| entries.downcast_mut::<PointEntries<T>>())
            .ok_or(RegistryError::Interface { point })
    }
}
/// Context passed to typed extension interface methods.
///
/// It is a borrowed view of the active host registry and can resolve other
/// extension points without retaining registry locks.
pub struct ExtensionContext<'a> {
    registry: Option<&'a CoreExtensionRegistry>,
    transport: Option<crate::SharedRpcTransport>,
    generation: u64,
    tasks: Option<crate::TaskRuntime>,
    task: Option<crate::TaskId>,
}

impl<'a> ExtensionContext<'a> {
    /// Creates a context over one registry snapshot.
    #[must_use]
    pub fn new(registry: &'a CoreExtensionRegistry) -> Self {
        Self {
            registry: Some(registry),
            transport: None,
            generation: 0,
            tasks: None,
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
            tasks: None,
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
            tasks: None,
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
            tasks: None,
            task: None,
        }
    }

    /// Attaches the task runtime and current task id.
    #[must_use]
    pub fn with_task_runtime(mut self, runtime: crate::TaskRuntime, task: crate::TaskId) -> Self {
        self.tasks = Some(runtime);
        self.task = Some(task);
        self
    }

    /// Returns an owned task context when the runtime is available.
    #[must_use]
    pub fn task_cx(&self) -> Option<crate::Cx> {
        Some(crate::Cx::new(
            self.tasks.clone()?,
            self.task?,
            self.transport.clone(),
            self.generation,
        ))
    }

    /// Creates the generated handle for a single-provider point.
    ///
    /// # Panics
    ///
    /// Panics when the context was created without a scheduler.
    #[must_use]
    pub fn get_extension_handle<T: crate::ExtensionTrait + ?Sized>(
        &self,
        point: ExtensionPoint<T>,
    ) -> T::Handle {
        let transport = self
            .transport
            .clone()
            .expect("ExtensionContext has no scheduler");
        T::create_handle(
            transport,
            crate::RemoteTarget::new(point.id(), self.generation),
        )
    }

    /// Returns all active implementations for a point.
    #[must_use]
    pub fn get_extensions<T: ?Sized + 'static>(&self, point: ExtensionPoint<T>) -> Vec<Arc<T>> {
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
    pub fn get_extension<T: ?Sized + 'static>(&self, point: ExtensionPoint<T>) -> Arc<T> {
        self.registry
            .expect("ExtensionContext has no registry")
            .get_extension(point)
    }

    /// Returns the single active implementation for a point.
    pub fn try_get_extension<T: ?Sized + 'static>(
        &self,
        point: ExtensionPoint<T>,
    ) -> Result<Arc<T>, RegistryError> {
        let Some(registry) = self.registry else {
            return Err(RegistryError::Missing { point: point.id() });
        };
        registry.try_get_extension(point)
    }
}

impl CoreExtensionRegistry {
    /// Registers one instance on a single-cardinality point.
    ///
    /// The implementation id is the point id. Use [`Self::register`] for
    /// many-cardinality points or explicit implementation ids.
    pub fn register_extension<T: ?Sized + 'static>(
        &mut self,
        point: ExtensionPoint<T>,
        instance: Arc<T>,
    ) -> Result<(), RegistryError> {
        if point.cardinality() != Cardinality::Single {
            return Err(RegistryError::Cardinality {
                point: point.id(),
                count: 1,
            });
        }
        self.replace(point, point.id(), instance)
    }
}
