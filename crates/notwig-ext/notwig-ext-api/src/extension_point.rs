use std::fmt;
use std::marker::PhantomData;

/// Typed key for one extension point.
///
/// The point contains only a stable identifier. Its interface and registered
/// implementations live in the host registry.
pub struct ExtensionPoint<T: ?Sized> {
    id: &'static str,
    cardinality: Cardinality,
    hash: Option<u64>,
    abi_version: Option<u32>,
    marker: PhantomData<fn() -> T>,
}

/// Cardinality policy for one extension point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality {
    /// Any number of implementations may be active.
    Many,
    /// Exactly one implementation may be active.
    Single,
}

impl<T: ?Sized> ExtensionPoint<T> {
    /// Creates a point with a stable namespaced identifier.
    #[must_use]
    pub const fn new(id: &'static str) -> Self {
        Self::many(id)
    }

    /// Creates a multi-implementation point.
    #[must_use]
    pub const fn many(id: &'static str) -> Self {
        Self {
            id,
            cardinality: Cardinality::Many,
            hash: None,
            abi_version: None,
            marker: PhantomData,
        }
    }

    /// Creates a single-active-implementation point.
    #[must_use]
    pub const fn single(id: &'static str) -> Self {
        Self {
            id,
            cardinality: Cardinality::Single,
            hash: None,
            abi_version: None,
            marker: PhantomData,
        }
    }

    /// Creates a typed multi-implementation point.
    ///
    /// The point records the trait id compiled into `T` so a load can reject an
    /// implementation built against a different trait version.
    #[must_use]
    pub const fn typed(id: &'static str) -> Self
    where
        T: crate::ExtensionTrait,
    {
        Self::typed_many(id)
    }

    /// Creates a typed multi-implementation point.
    #[must_use]
    pub const fn typed_many(id: &'static str) -> Self
    where
        T: crate::ExtensionTrait,
    {
        Self {
            id,
            cardinality: Cardinality::Many,
            hash: Some(T::HASH),
            abi_version: Some(T::ABI_VERSION),
            marker: PhantomData,
        }
    }

    /// Creates a typed single-active-implementation point.
    #[must_use]
    pub const fn typed_single(id: &'static str) -> Self
    where
        T: crate::ExtensionTrait,
    {
        Self {
            id,
            cardinality: Cardinality::Single,
            hash: Some(T::HASH),
            abi_version: Some(T::ABI_VERSION),
            marker: PhantomData,
        }
    }

    /// Creates a multi-implementation point with an explicit accepted contract.
    ///
    /// Root engines use this when the hash and ABI version they accept are not
    /// the ones compiled into `T` in the declaring crate.
    #[must_use]
    pub const fn with_trait_hash(id: &'static str, hash: u64, abi_version: u32) -> Self {
        Self {
            id,
            cardinality: Cardinality::Many,
            hash: Some(hash),
            abi_version: Some(abi_version),
            marker: PhantomData,
        }
    }

    /// Creates a single-active-implementation point with an explicit accepted
    /// contract.
    #[must_use]
    pub const fn with_trait_hash_single(id: &'static str, hash: u64, abi_version: u32) -> Self {
        Self {
            id,
            cardinality: Cardinality::Single,
            hash: Some(hash),
            abi_version: Some(abi_version),
            marker: PhantomData,
        }
    }

    /// Returns the point cardinality policy.
    #[must_use]
    pub const fn cardinality(&self) -> Cardinality {
        self.cardinality
    }

    /// Returns the stable point identifier.
    #[must_use]
    pub const fn id(&self) -> &'static str {
        self.id
    }

    /// Returns the structural hash recorded for this point, if it is typed.
    #[must_use]
    pub const fn hash(&self) -> Option<u64> {
        self.hash
    }

    /// Returns the ABI version recorded for this point, if it is typed.
    #[must_use]
    pub const fn abi_version(&self) -> Option<u32> {
        self.abi_version
    }
}

impl<T: ?Sized> Copy for ExtensionPoint<T> {}

impl<T: ?Sized> Clone for ExtensionPoint<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ?Sized> fmt::Debug for ExtensionPoint<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ExtensionPoint").field(&self.id).finish()
    }
}
