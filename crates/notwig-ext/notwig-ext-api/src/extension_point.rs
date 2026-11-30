use std::fmt;
use std::marker::PhantomData;

/// Typed key for one extension point.
///
/// The point contains only a stable identifier. Its interface and registered
/// implementations live in the host registry.
pub struct ExtensionPoint<T: ?Sized> {
    id: &'static str,
    cardinality: Cardinality,
    trait_id: Option<&'static str>,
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
            trait_id: None,
            marker: PhantomData,
        }
    }

    /// Creates a single-active-implementation point.
    #[must_use]
    pub const fn single(id: &'static str) -> Self {
        Self {
            id,
            cardinality: Cardinality::Single,
            trait_id: None,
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
            trait_id: Some(T::TRAIT_ID),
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
            trait_id: Some(T::TRAIT_ID),
            marker: PhantomData,
        }
    }

    /// Creates a multi-implementation point with an explicit accepted trait id.
    ///
    /// Root engines use this when the trait id they accept is not the id
    /// compiled into `T` in the declaring crate.
    #[must_use]
    pub const fn with_trait_id(id: &'static str, trait_id: &'static str) -> Self {
        Self {
            id,
            cardinality: Cardinality::Many,
            trait_id: Some(trait_id),
            marker: PhantomData,
        }
    }

    /// Creates a single-active-implementation point with an explicit accepted
    /// trait id.
    #[must_use]
    pub const fn with_trait_id_single(id: &'static str, trait_id: &'static str) -> Self {
        Self {
            id,
            cardinality: Cardinality::Single,
            trait_id: Some(trait_id),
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

    /// Returns the trait id recorded for this point, if it is typed.
    #[must_use]
    pub const fn trait_id(&self) -> Option<&'static str> {
        self.trait_id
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
