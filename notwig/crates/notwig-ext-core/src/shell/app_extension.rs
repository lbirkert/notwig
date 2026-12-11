//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_ext_core::{ExtensionError, Task};
use teilbar_ui::UiBuilder;

use crate::shell::regions::ShellRegion;
use crate::shell::ui_state::CoreUiState;
use crate::shell::views::shell::BuilderShellRegion;

/// Composes the shell region. All other extensions are reached through their
/// extension points, never through concrete implementation types.
#[derive(Clone, Default)]
pub struct AppExtension {
    shell: Option<Arc<dyn ShellRegion>>,
}

impl AppExtension {
    /// Uses an explicit shell implementation (mainly for tests).
    #[must_use]
    pub fn with_shell(shell: Arc<dyn ShellRegion>) -> Self {
        Self { shell: Some(shell) }
    }

    /// Draws the composed shell.
    pub fn draw_with(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let shell = self.shell.clone().unwrap_or_else(|| self.shell());
        Task::ready(Ok(shell.draw(state, ui.child())))
    }

    fn shell(&self) -> Arc<dyn ShellRegion> {
        Arc::new(BuilderShellRegion)
    }
}
