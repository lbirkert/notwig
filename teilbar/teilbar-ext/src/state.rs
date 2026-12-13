//! Host-owned state shared by extension calls.
//!
//! Packs declare the state they own with [`crate::ExtensionPack::defines_state`].
//! The host keeps the canonical value in a [`StateStore`], and extensions obtain
//! mutable access through [`crate::ExtensionContext::state`]. State is keyed by
//! the type's stable [`std::any::type_name`], not by `TypeId`, so the same key
//! can be used across native and WASM boundaries.
//!
//! The store currently hands out in-process mutable guards. The key and store
//! abstraction is deliberately transport-neutral: a WASM backend can expose the
//! same slots through shared memory without changing the extension-facing API.

use std::any::{Any, type_name};
use std::collections::BTreeMap;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard};

/// A type that can be registered as shared extension state.
///
/// The blanket implementation makes every `Send + Sync + 'static` type usable;
/// `state_id` is derived from [`std::any::type_name`] so pack declarations and
/// consumers agree on the same key without extra bookkeeping.
pub trait ExtensionState: Any + Send + Sync + 'static {
    /// Stable identifier used by the host store.
    fn state_id() -> &'static str {
        type_name::<Self>()
    }
}

impl<T: Any + Send + Sync + 'static> ExtensionState for T {}

/// The canonical host-side state table.
#[derive(Clone, Default)]
pub struct StateStore {
    values: Arc<Mutex<BTreeMap<String, Box<dyn Any + Send + Sync>>>>,
}

impl std::fmt::Debug for StateStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StateStore")
            .field("entries", &self.values.lock().map_or(0, |v| v.len()))
            .finish()
    }
}

impl StateStore {
    /// Inserts or replaces one state value.
    pub fn set<T: ExtensionState>(&self, value: T) {
        let mut values = self
            .values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        values.insert(T::state_id().to_owned(), Box::new(value));
    }

    /// Inserts a state value only when no value of that type exists.
    ///
    /// Returns `true` when the value was inserted. Pack-defined defaults use
    /// this so a host-published value always wins.
    pub fn insert_default<T: ExtensionState + Default>(&self) -> bool {
        let mut values = self
            .values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let id = T::state_id().to_owned();
        if values.contains_key(&id) {
            return false;
        }
        values.insert(id, Box::new(T::default()));
        true
    }

    /// Returns mutable access to one state value.
    #[must_use]
    pub fn get_mut<T: ExtensionState>(&self) -> Option<StateMut<'_, T>> {
        let values = self
            .values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !values.contains_key(T::state_id()) {
            return None;
        }
        Some(StateMut {
            values,
            id: T::state_id(),
            marker: PhantomData,
        })
    }

    /// Runs `f` with mutable access to one state value, when present.
    pub fn with_mut<T: ExtensionState, R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        self.get_mut::<T>().map(|mut state| f(&mut state))
    }

    /// Inserts an already-boxed value by state id.
    ///
    /// Pack initialization uses this to apply declared defaults without
    /// statically knowing every registered type.
    #[doc(hidden)]
    pub fn insert_erased(&self, id: impl Into<String>, value: Box<dyn Any + Send + Sync>) {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(id.into(), value);
    }

    /// Returns `true` when a value of type `T` is registered.
    #[must_use]
    pub fn contains<T: ExtensionState>(&self) -> bool {
        self.contains_id(T::state_id())
    }

    /// Returns `true` when a value with the given state id is registered.
    #[must_use]
    pub fn contains_id(&self, id: &str) -> bool {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(id)
    }

    /// Removes one state value.
    pub fn remove<T: ExtensionState>(&self) {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(T::state_id());
    }

    /// Removes every registered value.
    pub fn clear(&self) {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    /// Number of registered state values.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Returns `true` when no state has been registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Mutable guard for one registered state value.
pub struct StateMut<'a, T: ExtensionState> {
    values: MutexGuard<'a, BTreeMap<String, Box<dyn Any + Send + Sync>>>,
    id: &'static str,
    marker: PhantomData<T>,
}

impl<T: ExtensionState> Deref for StateMut<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.values
            .get(self.id)
            .and_then(|value| value.downcast_ref::<T>())
            .expect("extension state type does not match its registered key")
    }
}

impl<T: ExtensionState> DerefMut for StateMut<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.values
            .get_mut(self.id)
            .and_then(|value| value.downcast_mut::<T>())
            .expect("extension state type does not match its registered key")
    }
}

#[cfg(test)]
mod tests {
    use super::StateStore;

    #[derive(Debug, PartialEq, Eq)]
    struct Counter(u32);

    #[test]
    fn stores_and_mutates_typed_values() {
        let state = StateStore::default();
        assert!(!state.contains::<Counter>());
        state.set(Counter(1));
        assert_eq!(
            state.with_mut::<Counter, _>(|counter| {
                counter.0 += 1;
                counter.0
            }),
            Some(2)
        );
        state.remove::<Counter>();
        assert!(!state.contains::<Counter>());
    }

    #[test]
    fn defaults_do_not_replace_host_values() {
        #[derive(Default)]
        struct Settings {
            value: u32,
        }

        let state = StateStore::default();
        state.set(Settings { value: 9 });
        assert!(!state.insert_default::<Settings>());
        assert_eq!(state.with_mut::<Settings, _>(|s| s.value), Some(9));
    }

    #[test]
    fn cloned_stores_share_values() {
        let state = StateStore::default();
        let other = state.clone();
        state.set(42_u32);
        assert_eq!(other.with_mut::<u32, _>(|value| *value), Some(42));
    }
}
