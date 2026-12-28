//! Compatibility methods used by the application shell.
#![allow(dead_code)]

use std::ops::{Deref, DerefMut};

use crate::NotwigUi;

impl Deref for NotwigUi {
    type Target = crate::UiState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for NotwigUi {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl NotwigUi {
    /// The legacy shell performs frame preparation inside [`Self::show`].
    pub fn prepare_frame(
        &mut self,
        _ctx: &egui::Context,
        _doc: &notwig_core::ProjectDoc,
        _runtime: &crate::RuntimeView,
    ) {
    }
}
