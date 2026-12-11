//! Host-published per-frame context for core UI extensions.
//!
//! The host owns the project document, runtime projection and egui context.
//! It publishes them through the Teilbar shared-state table; extensions read
//! the current frame with [`HostUiContext::with_frame`].

use std::sync::{Arc, RwLock};

use notwig_core::ProjectDoc;

use crate::shell::runtime::RuntimeView;

/// Snapshot of host-owned values needed while an extension draws.
#[derive(Clone)]
pub struct HostUiFrame {
    /// Canonical project document.
    pub doc: ProjectDoc,
    /// Runtime projection for this frame.
    pub runtime: RuntimeView,
    /// Host egui context.
    pub ctx: egui::Context,
}

#[derive(Clone, Default)]
struct Inner {
    frame: Option<HostUiFrame>,
}

/// Shared handle published by the host and read by extensions.
#[derive(Clone, Default)]
pub struct HostUiContext {
    inner: Arc<RwLock<Inner>>,
}

impl HostUiContext {
    /// Replaces the current frame.
    pub fn set_frame(&self, doc: ProjectDoc, runtime: RuntimeView, ctx: egui::Context) {
        if let Ok(mut inner) = self.inner.write() {
            inner.frame = Some(HostUiFrame { doc, runtime, ctx });
        }
    }

    /// Runs `f` with the current frame, if the host published one.
    pub fn with_frame<R>(&self, f: impl FnOnce(&HostUiFrame) -> R) -> Option<R> {
        let inner = self.inner.read().ok()?;
        inner.frame.as_ref().map(f)
    }
}
