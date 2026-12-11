//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_ext_core::{ExtensionError, Task};
use teilbar_ui::UiBuilder;

use crate::shell::regions::ShellRegion;
use crate::shell::ui_state::CoreUiState;
use crate::shell::views::arranger::region::BuilderArrangerRegion;
use crate::shell::views::audio_editor::region::BuilderAudioEditorRegion;
use crate::shell::views::automation::region::BuilderAutomationEditorRegion;
use crate::shell::views::device_editor::region::BuilderDeviceEditorRegion;
use crate::shell::views::info::region::BuilderSidebarRegion;
use crate::shell::views::midi_editor::region::BuilderMidiEditorRegion;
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

    /// Draws the core extension and all registered regions.
    pub fn draw_with(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let shell = self
            .shell
            .clone()
            .unwrap_or_else(|| self.shell())
            .draw(state, ui.child());
        Task::new(async move {
            let mut ui = ui;
            ui.add(shell.await?);
            Ok(ui)
        })
    }

    fn shell(&self) -> Arc<dyn ShellRegion> {
        if let Some(shell) = &self.shell {
            return shell.clone();
        }
        Arc::new(BuilderShellRegion::with_regions(
            Arc::new(BuilderSidebarRegion),
            Arc::new(BuilderArrangerRegion::default()),
            Arc::new(BuilderAudioEditorRegion),
            Arc::new(BuilderMidiEditorRegion::default()),
            Arc::new(BuilderDeviceEditorRegion),
            Arc::new(BuilderAutomationEditorRegion),
        ))
    }
}
