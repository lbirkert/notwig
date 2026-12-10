//! Root extension that composes the major UI regions.

use std::sync::Arc;

use notwig_ext_core::{ExtensionError, PaneDrawers, Task};
use teilbar_ui::UiBuilder;

use crate::pane_drawers::{
    ArrangerDrawer, AudioEditorDrawer, AutomationEditorDrawer, DeviceEditorDrawer,
    ExtensionPanelDrawer, MidiDrawer, SidebarDrawer,
};
use crate::regions::{
    AppBarRegion, ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion,
    CommandPaletteRegion, DeviceEditorRegion, MidiEditorBottomPanelRegion, ShellRegion,
    SidebarRegion, StatusBarRegion, TopBarRegion, WindowsRegion,
};
use crate::ui_state::CoreUiState;
use crate::views::arranger::region::BuilderArrangerRegion;
use crate::views::audio_editor::region::BuilderAudioEditorRegion;
use crate::views::automation::region::BuilderAutomationEditorRegion;
use crate::views::device_editor::region::BuilderDeviceEditorRegion;
use crate::views::info::region::BuilderSidebarRegion;
use crate::views::midi_editor::region::BuilderMidiEditorRegion;
use crate::views::shell::chrome_drawers::{
    AppBarDrawer, CommandPaletteDrawer, StatusBarDrawer, TopBarDrawer, WindowsDrawer,
};
use crate::views::shell::{
    BuilderShellRegion, CoreAppBar, CoreCommandPalette, CoreStatusBar, CoreTopBar, RealWindows,
};

/// The built-in root extension.
///
/// It owns the top-level composition and recursively calls the region
/// extensions. Region implementations are resolved from the core registry at
/// construction time.
#[derive(Clone)]
pub struct AppExtension {
    shell: Option<Arc<dyn ShellRegion>>,
    app_bar: Arc<dyn AppBarRegion>,
    top_bar: Arc<dyn TopBarRegion>,
    status_bar: Arc<dyn StatusBarRegion>,
    windows: Arc<dyn WindowsRegion>,
    command_palette: Arc<dyn CommandPaletteRegion>,
}

impl Default for AppExtension {
    fn default() -> Self {
        Self {
            shell: None,
            app_bar: Arc::new(CoreAppBar),
            top_bar: Arc::new(CoreTopBar),
            status_bar: Arc::new(CoreStatusBar),
            windows: Arc::new(RealWindows),
            command_palette: Arc::new(CoreCommandPalette),
        }
    }
}

impl AppExtension {
    /// Uses an explicit shell implementation (mainly for tests and hosts that
    /// replace the built-in composition).
    #[must_use]
    pub fn with_shell(shell: Arc<dyn ShellRegion>) -> Self {
        Self {
            shell: Some(shell),
            ..Self::default()
        }
    }

    /// Returns host drawers that let each pane point run the real host drawing.
    #[must_use]
    pub fn pane_drawers(&self) -> PaneDrawers {
        let sidebar = Arc::new(BuilderSidebarRegion) as Arc<dyn SidebarRegion>;
        let arranger = Arc::new(BuilderArrangerRegion::default()) as Arc<dyn ArrangerRegion>;
        let audio = Arc::new(BuilderAudioEditorRegion) as Arc<dyn AudioEditorBottomPanelRegion>;
        let midi =
            Arc::new(BuilderMidiEditorRegion::default()) as Arc<dyn MidiEditorBottomPanelRegion>;
        let device = Arc::new(BuilderDeviceEditorRegion) as Arc<dyn DeviceEditorRegion>;
        let automation = Arc::new(BuilderAutomationEditorRegion) as Arc<dyn AutomationEditorRegion>;
        PaneDrawers {
            sidebar: Some(Arc::new(SidebarDrawer::new(sidebar))),
            arranger: Some(Arc::new(ArrangerDrawer::new(arranger))),
            audio_editor: Some(Arc::new(AudioEditorDrawer::new(audio))),
            midi_editor: Some(Arc::new(MidiDrawer::new(midi))),
            device_editor: Some(Arc::new(DeviceEditorDrawer::new(device))),
            automation_editor: Some(Arc::new(AutomationEditorDrawer::new(automation))),
            windows: Some(Arc::new(WindowsDrawer)),
            extension_bottom_panel: Some(Arc::new(ExtensionPanelDrawer)),
            app_bar: Some(Arc::new(AppBarDrawer)),
            top_bar: Some(Arc::new(TopBarDrawer)),
            status_bar: Some(Arc::new(StatusBarDrawer)),
            command_palette: Some(Arc::new(CommandPaletteDrawer)),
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
            .unwrap_or_else(|| self.shell())
            .draw(state, ui.child());
        Task::new(async move {
            let mut ui = ui;
            ui.add(shell.await?);
            Ok(ui)
        })
    }
}

impl AppExtension {
    fn shell(&self) -> Arc<dyn ShellRegion> {
        if let Some(shell) = &self.shell {
            return shell.clone();
        }
        Arc::new(
            BuilderShellRegion::with_regions(
                Arc::new(BuilderSidebarRegion),
                Arc::new(BuilderArrangerRegion::default()),
                Arc::new(BuilderAudioEditorRegion),
                Arc::new(BuilderMidiEditorRegion::default()),
                Arc::new(BuilderDeviceEditorRegion),
                Arc::new(BuilderAutomationEditorRegion),
            )
            .with_panes(
                self.app_bar.clone(),
                self.top_bar.clone(),
                self.status_bar.clone(),
                self.windows.clone(),
                self.command_palette.clone(),
            ),
        )
    }
}
