//! Typed host state shared with in-process and guest extensions.
//!
//! Hosts use this to expose frame-scoped services and snapshots to extensions
//! without making the values part of an ABI payload. Values are keyed by their
//! concrete [`TypeId`] and stored behind `Arc`, so consumers can clone a handle
//! and keep reading it after the host drops its own reference.

use std::any::{Any, TypeId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// A typed, shareable state table used by extension runtimes.
#[derive(Clone, Default)]
pub struct SharedState {
    values: Arc<Mutex<BTreeMap<TypeId, Arc<dyn Any + Send + Sync>>>>,
}

impl std::fmt::Debug for SharedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SharedState")
            .field("entries", &self.values.lock().map_or(0, |v| v.len()))
            .finish()
    }
}

impl SharedState {
    /// Inserts one value, replacing any previous value of the same type.
    pub fn set<T: Any + Send + Sync>(&self, value: T) {
        self.insert_arc(Arc::new(value));
    }

    /// Inserts a shared value, replacing any previous value of the same type.
    pub fn insert_arc<T: Any + Send + Sync>(&self, value: Arc<T>) {
        let key = TypeId::of::<T>();
        if let Ok(mut values) = self.values.lock() {
            values.insert(key, value);
        }
    }

    /// Returns the value of type `T`, if one was published.
    #[must_use]
    pub fn get<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let key = TypeId::of::<T>();
        let values = self.values.lock().ok()?;
        values.get(&key)?.clone().downcast::<T>().ok()
    }

    /// Returns the erased value for `type_id`, used by runtime transports.
    #[must_use]
    pub fn get_erased(&self, type_id: TypeId) -> Option<Arc<dyn Any + Send + Sync>> {
        let values = self.values.lock().ok()?;
        values.get(&type_id).cloned()
    }

    /// Removes one value of type `T`.
    pub fn remove<T: Any + Send + Sync>(&self) {
        if let Ok(mut values) = self.values.lock() {
            values.remove(&TypeId::of::<T>());
        }
    }

    /// Removes every published value.
    pub fn clear(&self) {
        if let Ok(mut values) = self.values.lock() {
            values.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SharedState;

    #[test]
    fn stores_and_replaces_typed_values() {
        let state = SharedState::default();
        assert!(state.get::<String>().is_none());
        state.set("first".to_owned());
        assert_eq!(
            state.get::<String>().as_deref().map(String::as_str),
            Some("first")
        );
        state.set("second".to_owned());
        assert_eq!(
            state.get::<String>().as_deref().map(String::as_str),
            Some("second")
        );
        state.remove::<String>();
        assert!(state.get::<String>().is_none());
    }

    #[test]
    fn cloned_handles_share_values() {
        let state = SharedState::default();
        let other = state.clone();
        state.set(42_u32);
        assert_eq!(other.get::<u32>().as_deref(), Some(&42));
    }
}
