//! Host-side shell composition seam.
//!
//! This is not an extension point. It exists so hosts and tests can replace
//! the composed shell; the shell itself draws by calling extension points.

use teilbar_ui::UiBuilder;

use crate::shell::runtime::RuntimeView;
use crate::state::AppUiState;
use notwig_core::ProjectDoc;

/// Draws the application shell into `ui`.
pub trait ShellRegion: Send + Sync {
    fn draw(
        &self,
        ui_state: &mut AppUiState,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        ui: UiBuilder,
    ) -> UiBuilder;
}
