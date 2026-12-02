//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_ext_api::{CoreExtensionRegistry, ExtensionError, Task, UiBuilder};

use crate::regions::{
    ArrangerRegion, AudioEditorBottomPanelRegion, EP_CORE_ARRANGER,
    EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL, EP_CORE_SHELL, EP_CORE_SIDEBAR, ShellRegion, SidebarRegion,
};
use crate::ui_state::CoreUiState;

/// Guest-leaf key used to render the legacy application surface while regions
/// migrate to the builder.
pub const LEGACY_APP_LEAF: &str = "notwig.core.app";

/// The built-in root extension.
///
/// It owns the top-level composition and recursively calls the region
/// extensions. Region implementations are resolved from the core registry at
/// construction time.
#[derive(Clone, Default)]
pub struct AppExtension {
    shell: Option<Arc<dyn ShellRegion>>,
    sidebar: Option<Arc<dyn SidebarRegion>>,
    arranger: Option<Arc<dyn ArrangerRegion>>,
    audio_editor_bottom_panel: Option<Arc<dyn AudioEditorBottomPanelRegion>>,
}

impl AppExtension {
    /// Resolves the currently registered core region extensions.
    #[must_use]
    pub fn from_registry(registry: &CoreExtensionRegistry) -> Self {
        Self {
            shell: registry.try_get_extension(EP_CORE_SHELL).ok(),
            sidebar: registry.try_get_extension(EP_CORE_SIDEBAR).ok(),
            arranger: registry.try_get_extension(EP_CORE_ARRANGER).ok(),
            audio_editor_bottom_panel: registry
                .try_get_extension(EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL)
                .ok(),
        }
    }

    fn has_regions(&self) -> bool {
        self.shell.is_some()
            || self.sidebar.is_some()
            || self.arranger.is_some()
            || self.audio_editor_bottom_panel.is_some()
    }

    /// Draws the core extension and all registered regions.
    pub fn draw_with(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        if !self.has_regions() {
            let mut ui = ui;
            ui.guest_egui(LEGACY_APP_LEAF, ui.available_size());
            return Task::ready(Ok(ui));
        }
        let shell = self
            .shell
            .as_ref()
            .map(|region| region.draw(state, ui.child()));
        let sidebar = self
            .sidebar
            .as_ref()
            .map(|region| region.draw(state, ui.child()));
        let arranger = self
            .arranger
            .as_ref()
            .map(|region| region.draw(state, ui.child()));
        let audio_editor_bottom_panel = self
            .audio_editor_bottom_panel
            .as_ref()
            .map(|region| region.draw(state, ui.child()));
        Task::new(async move {
            let mut ui = ui;
            if let Some(task) = shell {
                ui.add(task.await?);
            }
            if let Some(task) = sidebar {
                ui.add(task.await?);
            }
            if let Some(task) = arranger {
                ui.add(task.await?);
            }
            if let Some(task) = audio_editor_bottom_panel {
                ui.add(task.await?);
            }
            Ok(ui)
        })
    }
}

/// Shell region that renders the legacy application surface as one guest leaf.
///
/// This is the bridge used until the shell is ported to `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct LegacyShellRegion;

impl ShellRegion for LegacyShellRegion {
    fn draw(
        &self,
        _state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        ui.guest_egui(LEGACY_APP_LEAF, ui.available_size());
        Task::ready(Ok(ui))
    }
}
