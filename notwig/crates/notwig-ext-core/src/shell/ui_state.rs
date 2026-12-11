//! Borrowed state passed to the core extension regions.

use notwig_core::ProjectDoc;

use crate::shell::runtime::RuntimeView;
use crate::shell::views::shell::AppUiState;

/// Borrowed application state for one core-extension frame.
pub struct CoreUiState<'a> {
    /// Interactive view state and intents.
    pub ui: &'a mut AppUiState,
    /// Canonical project document.
    pub doc: &'a ProjectDoc,
    /// Runtime projection for the frame.
    pub runtime: &'a RuntimeView,
    /// Host egui context for viewport commands.
    pub ctx: &'a egui::Context,
}
