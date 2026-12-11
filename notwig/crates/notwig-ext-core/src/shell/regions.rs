//! Host-side shell composition seam.
//!
//! This is not an extension point. It exists so hosts and tests can replace
//! the composed shell; the shell itself draws by calling extension points.

use teilbar_ui::UiBuilder;

use crate::state::AppStateData;

/// Draws the application shell into `ui`.
pub trait ShellRegion: Send + Sync {
    fn draw(&self, state: &mut AppStateData, ui: UiBuilder) -> UiBuilder;
}
