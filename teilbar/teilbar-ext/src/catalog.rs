//! Direct in-process catalog of typed extension handles.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use crate::extension_point::ExtensionPoint;

pub(crate) struct CatalogEntry {
    pub point_id: String,
    pub implementation_id: String,
    pub hash: u64,
    pub abi_version: u32,
    pub families: Vec<String>,
    pub handle: Arc<dyn Any + Send + Sync>,
}

#[derive(Default)]
struct CatalogInner {
    entries: BTreeMap<String, Vec<CatalogEntry>>,
    families: BTreeMap<String, BTreeSet<String>>,
    active: BTreeMap<String, String>,
}

/// Shared catalog used by host and extension contexts.
#[derive(Clone, Default)]
pub struct ExtensionCatalog {
    inner: Arc<Mutex<CatalogInner>>,
}

impl ExtensionCatalog {
    /// Creates an empty catalog.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn add_erased(&self, entry: CatalogEntry) {
        let mut inner = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !entry.families.is_empty() {
            for family in &entry.families {
                inner
                    .families
                    .entry(family.clone())
                    .or_default()
                    .insert(entry.point_id.clone());
            }
        }
        inner
            .active
            .entry(entry.point_id.clone())
            .or_insert_with(|| entry.implementation_id.clone());
        inner
            .entries
            .entry(entry.point_id.clone())
            .or_default()
            .push(entry);
    }

    pub fn merge_from(&self, other: &Self) {
        let inner = other
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for entries in inner.entries.values() {
            for entry in entries {
                self.add_erased(CatalogEntry {
                    point_id: entry.point_id.clone(),
                    implementation_id: entry.implementation_id.clone(),
                    hash: entry.hash,
                    abi_version: entry.abi_version,
                    families: entry.families.clone(),
                    handle: Arc::clone(&entry.handle),
                });
            }
        }
    }

    /// Removes every implementation of one point id.
    pub fn remove_point(&self, point_id: &str) {
        let mut inner = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        inner.entries.remove(point_id);
        inner.active.remove(point_id);
        for members in inner.families.values_mut() {
            members.remove(point_id);
        }
    }

    /// Resolves the active handle for one point.
    #[must_use]
    pub fn get<P: ExtensionPoint>(&self, point: P) -> Option<P::Handle> {
        let inner = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let point_id = point.target_id();
        let entry = inner.entries.get(&point_id)?.first()?;
        entry.handle.downcast_ref::<P::Handle>().cloned()
    }

    /// Resolves every handle in one keyed family.
    #[must_use]
    pub fn family<P: ExtensionPoint>(&self, point: P) -> Vec<P::Handle> {
        let inner = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(family) = P::all_target_id() {
            let mut handles = Vec::new();
            if let Some(members) = inner.families.get(&family) {
                for member in members {
                    if let Some(entries) = inner.entries.get(member) {
                        handles.extend(
                            entries
                                .iter()
                                .filter_map(|entry| entry.handle.downcast_ref::<P::Handle>())
                                .map(std::clone::Clone::clone),
                        );
                    }
                }
            }
            handles
        } else {
            inner
                .entries
                .get(&point.target_id())
                .into_iter()
                .flatten()
                .filter_map(|entry| entry.handle.downcast_ref::<P::Handle>())
                .map(std::clone::Clone::clone)
                .collect()
        }
    }

    /// Returns the number of implementations registered on one point id.
    pub(crate) fn entries(&self) -> Vec<(String, String, u64, u32, Vec<String>)> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entries
            .values()
            .flatten()
            .map(|entry| {
                (
                    entry.point_id.clone(),
                    entry.implementation_id.clone(),
                    entry.hash,
                    entry.abi_version,
                    entry.families.clone(),
                )
            })
            .collect()
    }

    /// Returns the number of implementations registered on one point id.
    #[must_use]
    pub fn count(&self, point_id: &str) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entries
            .get(point_id)
            .map_or(0, Vec::len)
    }

    /// Returns every registered point id.
    #[must_use]
    pub fn point_ids(&self) -> Vec<String> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entries
            .keys()
            .cloned()
            .collect()
    }
}
