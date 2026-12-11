#![forbid(unsafe_code)]

//! The built-in Notwig core extension.
//!
//! This crate implements the core extension surfaces — the application shell,
//! arranger, editors, panels, runtime projections, and their widgets — on top of
//! the extension API in `notwig-ext-api` and the drawing toolkit in
//! `notwig-ui`. It is conceptually a separate extension package; the code lives
//! here until it is split into dedicated `notwig-ext-*` crates.

pub use notwig_ui::components::*;
pub use notwig_ui::*;

pub mod commands;
pub mod format;

pub mod intent;
pub mod regions;
pub mod runtime;

pub mod ui_state;
pub mod waveform;

pub use notwig_core::curve_selection;
pub use notwig_core::{
    SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, beats_to_time, snap_step_label, snap_time,
};
pub use notwig_ext_core::Clipboard;
pub use notwig_ext_core::clipboard;
pub use notwig_ui::{area, extension_ui, line_editor, timeline_grid};

/// Builds the command context for the current selection and runtime view.
#[must_use]
pub fn command_context(
    ui: &AppUiState,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
) -> notwig_ext_core::CommandContext {
    AppUiState::command_context(ui, doc, runtime)
}

/// Opens the device browser for a track chain.
pub fn open_device_browser(
    ui: &mut AppUiState,
    track_id: notwig_core::TrackId,
    chain_id: notwig_core::DeviceChainId,
    index: usize,
) {
    ui.open_device_browser(track_id, chain_id, index);
}

pub use crate::arranger::BuilderArrangerRegion;
pub use crate::arranger::edit::{clamp_node_shift, paste_target};
pub use crate::audio_editor::{AUDIO_SUB_EDITOR_LEAF_PREFIX, BuilderAudioEditorRegion};
pub use crate::audio_editor::{AudioSubEditor, ClipEditorState, ClipLane};
pub use crate::automation::AutomationEditorState;
pub use crate::automation_editor::BuilderAutomationEditorRegion;
pub use crate::device_editor::{BuilderDeviceEditorRegion, DEVICE_PANEL_LEAF_PREFIX};
pub use crate::midi_editor::BuilderMidiEditorRegion;
pub use crate::midi_editor::MidiEditorState;
pub use crate::settings::SettingsCategory;
pub use crate::sidebar::BuilderSidebarRegion;
pub use crate::state::AppUiState;
pub use crate::state::{
    EditFocus, Notification, NotificationKind, OpenedEditor, Selection, UiState, Viewport,
};
pub use crate::{SHELL_BOTTOM_HEIGHT, SHELL_TOP_HEIGHT, SIDEBAR_WIDTH};
pub use commands::{CommandRegistry, KeyChord, ShortcutCommand, Shortcuts};
pub use format::{format_db, format_param};
pub use intent::{DropAudioTarget, ExportBitDepth, ExportFormat, ExportOptions, UiIntent};
pub use regions::ShellRegion;
pub use runtime::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioInputView, AudioSettingsValue, AudioSettingsView, DspAnalysisView,
    ExtensionIndexDeviceView, ExtensionIndexEntryView, ExtensionIndexUrlView, ExtensionInfoView,
    ExtensionStatusView, MAX_AUDIO_BLOCK_SIZE, MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY,
    MeterValues, PluginEntry, ProjectPickerAction, ProjectPickerView, RecentProjectView,
    RecordingTakeView, RecoveryCandidateView, RecoveryView, RuntimeView,
};
pub use ui_state::CoreUiState;

pub const EXTENSION_BOTTOM_PANEL_LEAF_PREFIX: &str = "notwig.core.extension_bottom_panel:";
pub use notwig_ui::shell_widgets::drop_target::DragPreview;
pub use notwig_ui::shell_widgets::format_beats;
pub use notwig_ui::shell_widgets::icons::Icon;
pub use waveform::{AudioWaveform, WaveformCache};

pub(crate) use notwig_ui::shell_widgets::{drop_target, theme, timeline};

/// Installs the shared theme and fonts before the first frame is painted.
pub fn configure(ctx: &egui::Context) {
    notwig_ui::shell_widgets::theme::apply(ctx);
    notwig_ui::configure_style((*ctx.style()).clone());
}

/// Synchronises the guest `UiBuilder` layout engine with the host font metrics.
pub fn update_ui_assets(pixels_per_point: f32) {
    let version = ((pixels_per_point.max(0.0) * 1000.0).round() as u64).max(1);
    teilbar_ui::update_assets(notwig_ui::shell_widgets::theme::ui_assets(
        version,
        pixels_per_point,
    ));
}

#[doc(hidden)]
pub mod test_api {
    pub use crate::shell::fine_drag::test_api as fine_drag;
    pub use crate::shell::line_editor::test_api as line_editor;
    pub use crate::shell::test_api as shell;
    pub use crate::shell::waveform::test_api as waveform;
    pub use notwig_ui::shell_widgets::drop_target::test_api as drop_target;
    pub use notwig_ui::shell_widgets::test_api as widgets;
}
