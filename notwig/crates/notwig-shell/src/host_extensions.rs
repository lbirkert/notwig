//! Host implementations of the core pane points.
//!
//! Each implementation owns its drawing: chrome panes call their drawer, and
//! regions call their region trait directly with the frame's `CoreUiState`.
//! No pane-drawer registry is involved.

use notwig_ext_core::prelude::*;
use notwig_ext_core::{
    AppBar, AppBarEp, Arranger, ArrangerEp, AudioEditor, AudioEditorEp, AutomationEditor,
    AutomationEditorEp, CommandPalette, CommandPaletteEp, DeviceEditor, DeviceEditorEp,
    ExtensionBottomPanel, ExtensionBottomPanelEp, MidiEditor, MidiEditorEp, Sidebar, SidebarEp,
    StatusBar, StatusBarEp, TopBar, TopBarEp, Windows, WindowsEp,
};

use crate::regions::{
    ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion, DeviceEditorRegion,
    MidiEditorBottomPanelRegion, SidebarRegion,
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

/// Draws a region with the frame's scoped `CoreUiState`.
fn draw_region(
    ui: UiBuilder,
    draw: impl for<'a> FnOnce(&mut CoreUiState<'a>, UiBuilder) -> Result<UiBuilder, ExtensionError>,
) -> Result<UiBuilder, ExtensionError> {
    let mut slot = Some(ui);
    let result = notwig_ext_core::core_ui_state::<CoreUiState<'_>, _>(|state| {
        let taken = slot.take().expect("ui was already taken");
        draw(state, taken)
    });
    result.unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
}

/// Host implementation of the app bar point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostAppBar;

impl AppBar for HostAppBar {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        AppBarDrawer.draw(&mut ui);
        Ok(ui)
    }
}

/// Host implementation of the top bar point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostTopBar;

impl TopBar for HostTopBar {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        TopBarDrawer.draw(&mut ui);
        Ok(ui)
    }
}

/// Host implementation of the status bar point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostStatusBar;

impl StatusBar for HostStatusBar {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        StatusBarDrawer.draw(&mut ui);
        Ok(ui)
    }
}

/// Host implementation of the command palette point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostCommandPalette;

impl CommandPalette for HostCommandPalette {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        CommandPaletteDrawer.draw(&mut ui);
        Ok(ui)
    }
}

/// Host implementation of the windows point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostWindows;

impl Windows for HostWindows {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        WindowsDrawer.draw(&mut ui);
        Ok(ui)
    }
}

/// Host implementation of the sidebar point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostSidebar;

impl Sidebar for HostSidebar {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            notwig_ext_core::block_on(BuilderSidebarRegion.draw(state, ui))
        })
    }
}

/// Host implementation of the arranger point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostArranger;

impl Arranger for HostArranger {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            let region = BuilderArrangerRegion::default();
            notwig_ext_core::block_on(region.draw(state, ui))
        })
    }
}

/// Host implementation of the audio editor point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostAudioEditor;

impl AudioEditor for HostAudioEditor {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            notwig_ext_core::block_on(BuilderAudioEditorRegion.draw(state, ui))
        })
    }
}

/// Host implementation of the MIDI editor point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostMidiEditor;

impl MidiEditor for HostMidiEditor {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            let region = BuilderMidiEditorRegion::default();
            notwig_ext_core::block_on(region.draw(state, ui))
        })
    }
}

/// Host implementation of the device editor point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostDeviceEditor;

impl DeviceEditor for HostDeviceEditor {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            notwig_ext_core::block_on(BuilderDeviceEditorRegion.draw(state, ui))
        })
    }
}

/// Host implementation of the automation editor point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostAutomationEditor;

impl AutomationEditor for HostAutomationEditor {
    async fn draw(&self, _cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        draw_region(ui, |state, ui| {
            notwig_ext_core::block_on(BuilderAutomationEditorRegion.draw(state, ui))
        })
    }
}

/// Host implementation of the extension bottom panel point.
#[derive(Debug, Clone, Copy, Default)]
pub struct HostExtensionBottomPanel;

impl ExtensionBottomPanel for HostExtensionBottomPanel {
    async fn draw(&self, _cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        notwig_ext_core::core_ui_state::<CoreUiState<'_>, _>(|state| {
            let Some(panel_id) = state.ui.extension_bottom_panel.clone() else {
                return;
            };
            let theme = notwig_ui::Theme::default();
            let width = ui.available_size().x;
            let height = state.ui.extension_panel_height.max(120.0);
            let mut panel = ui.child_sized(egui::vec2(width, height));
            let mut column = panel.column(4.0, notwig_ui::ui_layout::Padding::same(6.0));
            let mut header = column.row(8.0, notwig_ui::ui_layout::Padding::ZERO);
            header.label_with_style(
                "Extension Panel",
                notwig_ui::ui_layout::UiTextStyle {
                    font: notwig_ui::ui_layout::UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            if header
                .button_with_id("extension_bottom_panel.close", "Close")
                .pressed()
            {
                state.ui.close_extension_bottom_panel();
            }
            column.add(header);
            column.guest_egui(
                format!(
                    "{}{panel_id}",
                    crate::views::bottom_panel::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX
                ),
                egui::vec2(width - 12.0, (height - 44.0).max(1.0)),
            );
            panel.add(column);
            ui.add(panel);
        });
        Ok(ui)
    }
}

/// Registers the core points and the host's direct implementations.
pub fn build(pack: &mut ExtensionPack) {
    notwig_ext_core::build(pack);
    pack.adds(AppBarEp, || HostAppBar);
    pack.adds(TopBarEp, || HostTopBar);
    pack.adds(StatusBarEp, || HostStatusBar);
    pack.adds(CommandPaletteEp, || HostCommandPalette);
    pack.adds(WindowsEp, || HostWindows);
    pack.adds(SidebarEp, || HostSidebar);
    pack.adds(ArrangerEp, || HostArranger);
    pack.adds(AudioEditorEp, || HostAudioEditor);
    pack.adds(MidiEditorEp, || HostMidiEditor);
    pack.adds(DeviceEditorEp, || HostDeviceEditor);
    pack.adds(AutomationEditorEp, || HostAutomationEditor);
    pack.adds(ExtensionBottomPanelEp, || HostExtensionBottomPanel);
}
