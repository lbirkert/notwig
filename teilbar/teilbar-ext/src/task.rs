//! Direct extension context and optional call tracing.

use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::catalog::ExtensionCatalog;
use crate::extension_point::ExtensionPoint;
use crate::state::{ExtensionState, StateMut, StateStore};

/// One completed or active extension call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionCallEntry {
    /// Monotonic call id.
    pub id: u64,
    /// Parent call id, when this call is nested.
    pub parent: Option<u64>,
    /// Nesting depth.
    pub depth: usize,
    /// Method name.
    pub method: String,
    /// Target implementation id.
    pub target: String,
    /// Duration in microseconds; `None` while the call is active.
    pub duration_us: Option<u64>,
}

struct TraceEntry {
    id: u64,
    parent: Option<u64>,
    depth: usize,
    method: String,
    target: String,
    started: Instant,
    duration: Option<Duration>,
}

#[derive(Default)]
struct TraceInner {
    next_id: u64,
    entries: Vec<TraceEntry>,
}

/// Shared per-frame extension call trace.
#[derive(Clone, Default)]
pub struct ExtensionCallTrace {
    inner: Arc<Mutex<TraceInner>>,
}

impl ExtensionCallTrace {
    /// Clears all entries and resets the id counter.
    pub fn begin_frame(&self) {
        let mut inner = self.inner.lock();
        inner.entries.clear();
        inner.next_id = 0;
    }

    /// Returns a snapshot of all entries.
    #[must_use]
    pub fn entries(&self) -> Vec<ExtensionCallEntry> {
        let inner = self.inner.lock();
        inner
            .entries
            .iter()
            .map(|entry| ExtensionCallEntry {
                id: entry.id,
                parent: entry.parent,
                depth: entry.depth,
                method: entry.method.clone(),
                target: entry.target.clone(),
                duration_us: entry
                    .duration
                    .map(|duration| u64::try_from(duration.as_micros()).unwrap_or(u64::MAX))
                    .or_else(|| {
                        Some(u64::try_from(entry.started.elapsed().as_micros()).unwrap_or(u64::MAX))
                    }),
            })
            .collect()
    }

    pub fn begin_call(&self, method: &str, target: &str) -> CallGuard {
        let mut inner = self.inner.lock();
        inner.next_id += 1;
        let id = inner.next_id;
        let parent = inner
            .entries
            .iter()
            .rev()
            .find(|entry| entry.duration.is_none())
            .map(|entry| entry.id);
        let depth = parent
            .and_then(|parent| {
                inner
                    .entries
                    .iter()
                    .find(|entry| entry.id == parent)
                    .map(|entry| entry.depth + 1)
            })
            .unwrap_or(0);
        inner.entries.push(TraceEntry {
            id,
            parent,
            depth,
            method: method.to_owned(),
            target: target.to_owned(),
            started: Instant::now(),
            duration: None,
        });
        CallGuard {
            trace: Arc::clone(&self.inner),
            id,
        }
    }

    fn finish_call(inner: &Arc<Mutex<TraceInner>>, id: u64) {
        let mut inner = inner.lock();
        if let Some(entry) = inner.entries.iter_mut().find(|entry| entry.id == id) {
            entry.duration = Some(entry.started.elapsed());
        }
    }
}

/// Records one call until dropped.
pub struct CallGuard {
    trace: Arc<Mutex<TraceInner>>,
    id: u64,
}

impl Drop for CallGuard {
    fn drop(&mut self) {
        ExtensionCallTrace::finish_call(&self.trace, self.id);
    }
}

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

/// Mutable extension context passed to authored methods.
#[derive(Clone)]
pub struct ExtensionContext {
    catalog: Arc<ExtensionCatalog>,
    state: StateStore,
    platform: ExtensionPlatform,
    trace: Option<Arc<ExtensionCallTrace>>,
}

impl ExtensionContext {
    /// Creates a context over one host catalog and state store.
    #[must_use]
    pub fn new(
        catalog: Arc<ExtensionCatalog>,
        state: StateStore,
        platform: ExtensionPlatform,
        trace: Option<Arc<ExtensionCallTrace>>,
    ) -> Self {
        Self {
            catalog,
            state,
            platform,
            trace,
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

    /// Returns the active call trace, if tracing is enabled.
    #[must_use]
    pub fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        self.trace.clone()
    }

    /// Resolves one typed extension handle.
    ///
    /// # Panics
    ///
    /// Panics when the point has no registered implementation.
    #[must_use]
    pub fn extension<P: ExtensionPoint>(&self, point: P) -> P::Handle {
        self.try_extension(point)
            .unwrap_or_else(|| panic!("extension point {} has no implementation", P::id()))
    }

    /// Resolves one typed extension handle, when present.
    #[must_use]
    pub fn try_extension<P: ExtensionPoint>(&self, point: P) -> Option<P::Handle> {
        let mut handle = self.catalog.get(point)?;
        P::set_trace(&mut handle, self.trace.clone());
        P::set_context(&mut handle, Some(self.clone()));
        Some(handle)
    }

    /// Resolves all handles in one keyed family.
    #[must_use]
    pub fn extensions<P: ExtensionPoint>(&self, point: P) -> Vec<P::Handle> {
        let mut handles = self.catalog.family(point);
        for handle in &mut handles {
            P::set_trace(handle, self.trace.clone());
            P::set_context(handle, Some(self.clone()));
        }
        handles
    }

    /// Returns mutable access to one shared state value.
    #[must_use]
    pub fn state<T: ExtensionState>(&self) -> Option<StateMut<'_, T>> {
        self.state.get_mut::<T>()
    }
}
