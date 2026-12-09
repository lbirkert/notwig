//! Native core region extension contracts.

use notwig_contracts::{ExtensionError, ExtensionPoint, Task, UiBuilder};

use crate::ui_state::CoreUiState;

/// Draws the application shell.
pub trait ShellRegion: Send + Sync {
    /// Draws the shell into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the left sidebar.
pub trait SidebarRegion: Send + Sync {
    /// Draws the sidebar into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the arranger.
pub trait ArrangerRegion: Send + Sync {
    /// Draws the arranger into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the audio-editor bottom panel.
pub trait AudioEditorBottomPanelRegion: Send + Sync {
    /// Draws the panel into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Core shell region point.
pub const EP_CORE_SHELL: ExtensionPoint<dyn ShellRegion> =
    ExtensionPoint::single("notwig.core.shell");
/// Core sidebar region point.
pub const EP_CORE_SIDEBAR: ExtensionPoint<dyn SidebarRegion> =
    ExtensionPoint::single("notwig.core.sidebar");
/// Core arranger region point.
pub const EP_CORE_ARRANGER: ExtensionPoint<dyn ArrangerRegion> =
    ExtensionPoint::single("notwig.core.arranger");
/// Core audio-editor bottom-panel point.
pub const EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL: ExtensionPoint<dyn AudioEditorBottomPanelRegion> =
    ExtensionPoint::single("notwig.core.audio_editor_bottom_panel");

/// Draws the MIDI-editor bottom panel.
pub trait MidiEditorBottomPanelRegion: Send + Sync {
    /// Draws the panel into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Core MIDI-editor bottom-panel point.
pub const EP_CORE_MIDI_EDITOR_BOTTOM_PANEL: ExtensionPoint<dyn MidiEditorBottomPanelRegion> =
    ExtensionPoint::single("notwig.core.midi_editor_bottom_panel");

/// Draws the device editor.
pub trait DeviceEditorRegion: Send + Sync {
    /// Draws the editor into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Core device-editor point.
pub const EP_CORE_DEVICE_EDITOR: ExtensionPoint<dyn DeviceEditorRegion> =
    ExtensionPoint::single("notwig.core.device_editor");

/// Draws the automation editor.
pub trait AutomationEditorRegion: Send + Sync {
    /// Draws the editor into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Core automation-editor point.
pub const EP_CORE_AUTOMATION_EDITOR: ExtensionPoint<dyn AutomationEditorRegion> =
    ExtensionPoint::single("notwig.core.automation_editor");
