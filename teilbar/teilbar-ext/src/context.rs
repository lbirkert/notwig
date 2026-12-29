//! Direct extension context.

use std::sync::Arc;

use crate::catalog::{ExtensionCatalog, ExtensionRef, ExtensionsRef};
use crate::extension_point::ExtensionPoint;
use crate::state::{ExtensionState, StateMut, StateStore};

/// Host platform an extension is running on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ExtensionPlatform {
    /// macOS host.
    MacOs,
    /// Windows host.
    Windows,
    /// Linux or another Unix host.
    Linux,
    /// Browser host.
    Web,
}

impl ExtensionPlatform {
    /// Returns the platform this process was built for.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Web
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    /// Returns true on macOS.
    #[must_use]
    pub const fn is_macos(self) -> bool {
        matches!(self, Self::MacOs)
    }
}

/// Context passed to authored methods.
#[derive(Clone)]
pub struct ExtensionContext {
    catalog: Arc<ExtensionCatalog>,
    state: StateStore,
    platform: ExtensionPlatform,
}

impl ExtensionContext {
    /// Creates a context over one host catalog and state store.
    #[must_use]
    pub fn new(
        catalog: Arc<ExtensionCatalog>,
        state: StateStore,
        platform: ExtensionPlatform,
    ) -> Self {
        Self {
            catalog,
            state,
            platform,
        }
    }

    /// Returns the host platform.
    #[must_use]
    pub const fn platform(&self) -> ExtensionPlatform {
        self.platform
    }

    /// Returns the shared state table.
    #[must_use]
    pub fn state_store(&self) -> &StateStore {
        &self.state
    }

    /// Resolves one typed extension implementation.
    ///
    /// # Panics
    ///
    /// Panics when the point has no registered implementation.
    #[must_use]
    pub fn extension<P: ExtensionPoint>(&self, point: P) -> ExtensionRef<'_, P> {
        self.try_extension(point)
            .unwrap_or_else(|| panic!("extension point {} has no implementation", P::id()))
    }

    /// Resolves one typed extension implementation, when present.
    #[must_use]
    pub fn try_extension<P: ExtensionPoint>(&self, point: P) -> Option<ExtensionRef<'_, P>> {
        self.catalog.get(point)
    }

    /// Resolves all implementations in one keyed family.
    #[must_use]
    pub fn extensions<P: ExtensionPoint>(&self, point: P) -> ExtensionsRef<'_, P> {
        self.catalog.family(point)
    }

    /// Returns mutable access to one shared state value.
    #[must_use]
    pub fn state<T: ExtensionState>(&self) -> Option<StateMut<'_, T>> {
        self.state.get_mut::<T>()
    }
}
