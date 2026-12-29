//! Direct in-process catalog of typed extension implementations.

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;

use parking_lot::{RwLock, RwLockReadGuard};

use crate::extension_point::ExtensionPoint;

pub(crate) struct CatalogEntry {
    pub point_id: String,
    pub declared_point_id: String,
    pub implementation_id: String,
    pub hash: u64,
    pub abi_version: u32,
    pub families: Vec<String>,
    pub owner_key: Option<u64>,
    pub owner_id: String,
    pub owner_name: String,
    pub interface: Arc<dyn Any + Send + Sync>,
}

#[allow(dead_code)]
pub(crate) struct CatalogEntrySnapshot {
    pub point_id: String,
    pub declared_point_id: String,
    pub implementation_id: String,
    pub hash: u64,
    pub abi_version: u32,
    pub families: Vec<String>,
    pub owner_key: Option<u64>,
    pub owner_id: String,
    pub owner_name: String,
}

#[derive(Default)]
struct CatalogInner {
    entries: BTreeMap<String, Vec<CatalogEntry>>,
    families: BTreeMap<String, BTreeSet<String>>,
}

/// Shared catalog used by host and extension contexts.
#[derive(Clone, Default)]
pub struct ExtensionCatalog {
    inner: Arc<RwLock<CatalogInner>>,
}

impl ExtensionCatalog {
    /// Creates an empty catalog.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn add_erased(&self, entry: CatalogEntry) {
        let mut inner = self.inner.write();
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
            .entries
            .entry(entry.point_id.clone())
            .or_default()
            .push(entry);
    }

    /// Copies all implementations from another catalog.
    pub fn merge_from(&self, other: &Self) {
        self.merge_from_owned(other, 0, "", "");
    }

    /// Copies all implementations and records the owning pack metadata.
    pub fn merge_from_owned(&self, other: &Self, owner_key: u64, owner_id: &str, owner_name: &str) {
        let entries = {
            let inner = other.inner.read();
            inner
                .entries
                .values()
                .flatten()
                .map(|entry| CatalogEntry {
                    point_id: entry.point_id.clone(),
                    declared_point_id: entry.declared_point_id.clone(),
                    implementation_id: entry.implementation_id.clone(),
                    hash: entry.hash,
                    abi_version: entry.abi_version,
                    families: entry.families.clone(),
                    owner_key: Some(owner_key),
                    owner_id: owner_id.to_owned(),
                    owner_name: owner_name.to_owned(),
                    interface: Arc::clone(&entry.interface),
                })
                .collect::<Vec<_>>()
        };
        for entry in entries {
            self.add_erased(entry);
        }
    }

    /// Removes every implementation of one point id.
    pub fn remove_point(&self, point_id: &str) {
        let mut inner = self.inner.write();
        inner.entries.remove(point_id);
        for members in inner.families.values_mut() {
            members.remove(point_id);
        }
    }

    /// Resolves the active implementation for one point.
    #[must_use]
    pub fn get<P: ExtensionPoint>(&self, point: P) -> Option<ExtensionRef<'_, P>> {
        let inner = self.inner.read();
        let target = point.target_id();
        let entries = inner.entries.get(&target)?;
        let exists = entries
            .iter()
            .any(|entry| entry.interface.is::<Arc<P::Interface>>());
        if !exists {
            return None;
        }
        Some(ExtensionRef {
            inner,
            target,
            _marker: PhantomData,
        })
    }

    /// Resolves every implementation in one point or keyed family.
    #[must_use]
    pub fn family<P: ExtensionPoint>(&self, point: P) -> ExtensionsRef<'_, P> {
        let inner = self.inner.read();
        let mut targets = Vec::new();
        if let Some(family) = P::all_target_id() {
            if let Some(members) = inner.families.get(&family) {
                for member in members {
                    if let Some(entries) = inner.entries.get(member) {
                        for entry in entries {
                            if entry.interface.is::<Arc<P::Interface>>() {
                                targets.push(member.clone());
                            }
                        }
                    }
                }
            }
        } else {
            let target = point.target_id();
            if let Some(entries) = inner.entries.get(&target) {
                for entry in entries {
                    if entry.interface.is::<Arc<P::Interface>>() {
                        targets.push(target.clone());
                    }
                }
            }
        }
        ExtensionsRef {
            inner,
            targets,
            _marker: PhantomData,
        }
    }

    /// Returns metadata for every registered implementation.
    pub(crate) fn entries(&self) -> Vec<CatalogEntrySnapshot> {
        self.inner
            .read()
            .entries
            .values()
            .flatten()
            .map(|entry| CatalogEntrySnapshot {
                point_id: entry.point_id.clone(),
                declared_point_id: entry.declared_point_id.clone(),
                implementation_id: entry.implementation_id.clone(),
                hash: entry.hash,
                abi_version: entry.abi_version,
                families: entry.families.clone(),
                owner_key: entry.owner_key,
                owner_id: entry.owner_id.clone(),
                owner_name: entry.owner_name.clone(),
            })
            .collect()
    }

    /// Returns the number of implementations registered on one point id.
    #[must_use]
    pub fn count(&self, point_id: &str) -> usize {
        self.inner.read().entries.get(point_id).map_or(0, Vec::len)
    }

    /// Returns every registered point id.
    #[must_use]
    pub fn point_ids(&self) -> Vec<String> {
        self.inner.read().entries.keys().cloned().collect()
    }
}

/// Borrowed guard exposing one extension implementation.
pub struct ExtensionRef<'a, P: ExtensionPoint> {
    inner: RwLockReadGuard<'a, CatalogInner>,
    target: String,
    _marker: PhantomData<fn() -> P>,
}

impl<P: ExtensionPoint> Deref for ExtensionRef<'_, P> {
    type Target = P::Interface;

    fn deref(&self) -> &Self::Target {
        let entry = self
            .inner
            .entries
            .get(&self.target)
            .and_then(|entries| entries.first())
            .expect("extension point resolution lost its implementation");
        entry
            .interface
            .downcast_ref::<Arc<P::Interface>>()
            .expect("extension point implementation has the wrong contract")
            .as_ref()
    }
}

/// Borrowed guard exposing every implementation in one point or keyed family.
pub struct ExtensionsRef<'a, P: ExtensionPoint> {
    inner: RwLockReadGuard<'a, CatalogInner>,
    targets: Vec<String>,
    _marker: PhantomData<fn() -> P>,
}

impl<'a, P: ExtensionPoint> ExtensionsRef<'a, P> {
    /// Returns the number of implementations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.targets.len()
    }

    /// Returns true when no implementation is present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    /// Iterates over the resolved implementations.
    pub fn iter(&self) -> ExtensionsIter<'_, 'a, P> {
        ExtensionsIter {
            parent: self,
            index: 0,
        }
    }

    fn resolve(&self, target: &str) -> &P::Interface {
        let entry = self
            .inner
            .entries
            .get(target)
            .and_then(|entries| entries.first())
            .expect("extension family resolution lost its implementation");
        entry
            .interface
            .downcast_ref::<Arc<P::Interface>>()
            .expect("extension family implementation has the wrong contract")
            .as_ref()
    }
}

impl<'a, 'b, P: ExtensionPoint> IntoIterator for &'b ExtensionsRef<'a, P> {
    type Item = &'b P::Interface;
    type IntoIter = ExtensionsIter<'b, 'a, P>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterator over one resolved extension family.
pub struct ExtensionsIter<'b, 'a, P: ExtensionPoint> {
    parent: &'b ExtensionsRef<'a, P>,
    index: usize,
}

impl<'b, P: ExtensionPoint> Iterator for ExtensionsIter<'b, '_, P> {
    type Item = &'b P::Interface;

    fn next(&mut self) -> Option<Self::Item> {
        let target = self.parent.targets.get(self.index)?;
        self.index += 1;
        Some(self.parent.resolve(target))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.parent.targets.len().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl<P: ExtensionPoint> ExactSizeIterator for ExtensionsIter<'_, '_, P> {}
