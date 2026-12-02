//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_ext_api::{
    AppExtension as AppExtensionTrait, ArrangerExtension, AudioEditorBottomPanelExtension,
    CoreExtensionRegistry, EP_NOTWIG_ARRANGER, EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL,
    EP_NOTWIG_SIDEBAR, ExtensionError, SidebarExtension, Task, UiBuilder,
};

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
    sidebar: Option<Arc<dyn SidebarExtension>>,
    arranger: Option<Arc<dyn ArrangerExtension>>,
    audio_editor_bottom_panel: Option<Arc<dyn AudioEditorBottomPanelExtension>>,
}

impl AppExtension {
    /// Resolves the currently registered core region extensions.
    #[must_use]
    pub fn from_registry(registry: &CoreExtensionRegistry) -> Self {
        Self {
            sidebar: registry.try_get_extension(EP_NOTWIG_SIDEBAR).ok(),
            arranger: registry.try_get_extension(EP_NOTWIG_ARRANGER).ok(),
            audio_editor_bottom_panel: registry
                .try_get_extension(EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL)
                .ok(),
        }
    }

    fn has_regions(&self) -> bool {
        self.sidebar.is_some()
            || self.arranger.is_some()
            || self.audio_editor_bottom_panel.is_some()
    }
}

impl AppExtensionTrait for AppExtension {
    fn draw(&self, ui: UiBuilder) -> Task<Result<UiBuilder, ExtensionError>> {
        if !self.has_regions() {
            let mut ui = ui;
            ui.guest_egui(LEGACY_APP_LEAF, ui.available_size());
            return Task::ready(Ok(ui));
        }
        let sidebar = self.sidebar.clone();
        let arranger = self.arranger.clone();
        let audio_editor_bottom_panel = self.audio_editor_bottom_panel.clone();
        Task::new(async move {
            let mut ui = ui;
            if let Some(extension) = sidebar {
                let child = ui.child();
                let child = extension.draw(child).await?;
                ui.add(child);
            }
            if let Some(extension) = arranger {
                let child = ui.child();
                let child = extension.draw(child).await?;
                ui.add(child);
            }
            if let Some(extension) = audio_editor_bottom_panel {
                let child = ui.child();
                let child = extension.draw(child).await?;
                ui.add(child);
            }
            Ok(ui)
        })
    }
}
