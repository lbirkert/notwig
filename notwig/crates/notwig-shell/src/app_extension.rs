//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_contracts::{CoreExtensionRegistry, ExtensionError, Task, UiBuilder};

use crate::regions::{EP_CORE_SHELL, ShellRegion};
use crate::ui_state::CoreUiState;
use crate::views::arranger::region::BuilderArrangerRegion;
use crate::views::audio_editor::region::BuilderAudioEditorRegion;
use crate::views::automation::region::BuilderAutomationEditorRegion;
use crate::views::device_editor::region::BuilderDeviceEditorRegion;
use crate::views::info::region::BuilderSidebarRegion;
use crate::views::midi_editor::region::BuilderMidiEditorRegion;
use crate::views::shell::BuilderShellRegion;

/// The built-in root extension.
///
/// It owns the top-level composition and recursively calls the region
/// extensions. Region implementations are resolved from the core registry at
/// construction time.
#[derive(Clone, Default)]
pub struct AppExtension {
    shell: Option<Arc<dyn ShellRegion>>,
}

impl AppExtension {
    /// Resolves the currently registered core region extensions.
    #[must_use]
    pub fn from_registry(registry: &CoreExtensionRegistry) -> Self {
        Self {
            shell: registry.try_get_extension(EP_CORE_SHELL).ok(),
        }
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
            .unwrap_or_else(default_shell)
            .draw(state, ui.child());
        Task::new(async move {
            let mut ui = ui;
            ui.add(shell.await?);
            Ok(ui)
        })
    }
}

fn default_shell() -> Arc<dyn ShellRegion> {
    Arc::new(BuilderShellRegion::with_regions(
        Arc::new(BuilderSidebarRegion),
        Arc::new(BuilderArrangerRegion::default()),
        Arc::new(BuilderAudioEditorRegion),
        Arc::new(BuilderMidiEditorRegion::default()),
        Arc::new(BuilderDeviceEditorRegion),
        Arc::new(BuilderAutomationEditorRegion),
    ))
}
