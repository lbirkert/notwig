//! Native core region contracts.
//!
//! The built-in shell composes these regions directly; they are ordinary
//! trait objects, not extension points.

use notwig_ext_core::{ExtensionError, Task};
use teilbar_ui::UiBuilder;

use crate::shell::ui_state::CoreUiState;

/// Draws the application shell.
pub trait ShellRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the left sidebar.
pub trait SidebarRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the arranger.
pub trait ArrangerRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the audio-editor bottom panel.
pub trait AudioEditorBottomPanelRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the MIDI-editor bottom panel.
pub trait MidiEditorBottomPanelRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the device editor.
pub trait DeviceEditorRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the automation editor.
pub trait AutomationEditorRegion: Send + Sync {
    /// Draws the region into `ui`.
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>>;
}

/// Draws the application bar.
pub trait AppBarRegion: Send + Sync {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>>;
}

/// Draws the top toolbar.
pub trait TopBarRegion: Send + Sync {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>>;
}

/// Draws the status bar.
pub trait StatusBarRegion: Send + Sync {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>>;
}

/// Draws the modal windows and dialogs.
pub trait WindowsRegion: Send + Sync {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>>;
}

/// Draws the command palette.
pub trait CommandPaletteRegion: Send + Sync {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: &mut UiBuilder,
    ) -> Task<Result<(), ExtensionError>>;
}
