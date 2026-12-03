#![forbid(unsafe_code)]

//! The built-in Notwig core extension.
//!
//! This crate implements the core extension surfaces — the application shell,
//! arranger, editors, panels, runtime projections, and their widgets — on top of
//! the extension API in `notwig-ext-api` and the drawing toolkit in
//! `notwig-ui`. It is conceptually a separate extension package; the code lives
//! here until it is split into dedicated `notwig-ext-*` crates.

pub use notwig_ext_api::components::*;
pub use notwig_ui::*;

pub mod app_extension;
pub mod automation;
pub mod commands;
pub mod format;
pub mod intent;
pub mod regions;
pub mod runtime;
pub mod state;
pub mod ui_state;
pub mod views;
pub mod waveform;
pub mod widgets;

pub use notwig_ext_api::Clipboard;
pub use notwig_ext_api::{
    SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, area, beats_to_time, clipboard,
    curve_selection, extension_ui, line_editor, snap_step_label, snap_time, timeline_grid,
};

pub use app_extension::{AppExtension, LEGACY_APP_LEAF, LegacyShellRegion};

/// Builds the command context for the current selection and runtime view.
#[must_use]
/// Draws the application body without the builder chrome.
pub fn show_body(
    ui: &mut NotwigUi,
    ctx: &egui::Context,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
    left_inset: f32,
    top_inset: f32,
    bottom_inset: f32,
) -> Vec<UiIntent> {
    ui.show_body(ctx, doc, runtime, left_inset, top_inset, bottom_inset)
}

/// Draws the application without the status bar.
pub fn show_without_status(
    ui: &mut NotwigUi,
    ctx: &egui::Context,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
) -> Vec<UiIntent> {
    ui.show_without_status(ctx, doc, runtime)
}

/// Paints an extension bottom panel inside a builder guest leaf.
pub fn paint_extension_bottom_panel_leaf(
    ui: &mut NotwigUi,
    ctx: &egui::Context,
    doc: &notwig_core::ProjectDoc,
    panel_id: &str,
    rect: egui::Rect,
) {
    ui.extension_bottom_panel_leaf(ctx, doc, panel_id, rect);
}

/// Paints an extension audio sub-editor inside a builder guest leaf.
pub fn paint_audio_sub_editor_leaf(
    ui: &mut NotwigUi,
    ctx: &egui::Context,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
    clip_id: notwig_core::ClipId,
    editor_id: &str,
    rect: egui::Rect,
) {
    ui.audio_sub_editor_leaf(ctx, doc, runtime, clip_id, editor_id, rect);
}

/// Paints a device-owned panel inside a builder guest leaf.
pub fn paint_device_panel_leaf(
    ui: &mut NotwigUi,
    ctx: &egui::Context,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
    device_id: notwig_core::DeviceId,
    rect: egui::Rect,
) {
    ui.device_panel_leaf(ctx, doc, runtime, device_id, rect);
}

/// Opens the device browser for a track chain.
pub fn open_device_browser(
    ui: &mut NotwigUi,
    track_id: notwig_core::TrackId,
    chain_id: notwig_core::DeviceChainId,
    index: usize,
) {
    ui.open_device_browser(track_id, chain_id, index);
}

pub fn command_context(
    ui: &NotwigUi,
    doc: &notwig_core::ProjectDoc,
    runtime: &RuntimeView,
) -> notwig_core::CommandContext {
    NotwigUi::command_context(ui, doc, runtime)
}
pub use commands::{CommandRegistry, KeyChord, ShortcutCommand, Shortcuts};
pub use format::{format_db, format_param};
pub use intent::{DropAudioTarget, ExportBitDepth, ExportFormat, ExportOptions, UiIntent};
pub use regions::{
    ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion, DeviceEditorRegion,
    EP_CORE_ARRANGER, EP_CORE_AUDIO_EDITOR_BOTTOM_PANEL, EP_CORE_AUTOMATION_EDITOR,
    EP_CORE_DEVICE_EDITOR, EP_CORE_MIDI_EDITOR_BOTTOM_PANEL, EP_CORE_SHELL, EP_CORE_SIDEBAR,
    MidiEditorBottomPanelRegion, ShellRegion, SidebarRegion,
};
pub use runtime::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioInputView, AudioSettingsValue, AudioSettingsView, DspAnalysisView,
    ExtensionIndexDeviceView, ExtensionIndexEntryView, ExtensionIndexUrlView, ExtensionInfoView,
    ExtensionStatusView, MAX_AUDIO_BLOCK_SIZE, MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY,
    MeterValues, PluginEntry, ProjectPickerAction, ProjectPickerView, RecentProjectView,
    RecordingTakeView, RuntimeView,
};
pub use state::{
    EditFocus, Notification, NotificationKind, OpenedEditor, Selection, UiState, Viewport,
};
pub use ui_state::CoreUiState;
pub use views::arranger::ClipDrag;
pub use views::arranger::edit::{clamp_node_shift, paste_target};
pub use views::arranger::region::BuilderArrangerRegion;
pub use views::audio_editor::region::{AUDIO_SUB_EDITOR_LEAF_PREFIX, BuilderAudioEditorRegion};
pub use views::audio_editor::{AudioSubEditor, ClipEditorState, ClipLane};
pub use views::automation::AutomationEditorState;
pub use views::automation::region::BuilderAutomationEditorRegion;
pub use views::bottom_panel::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX;
pub use views::device_editor::region::{BuilderDeviceEditorRegion, DEVICE_PANEL_LEAF_PREFIX};
pub use views::info::region::BuilderSidebarRegion;
pub use views::midi_editor::MidiEditorState;
pub use views::midi_editor::region::BuilderMidiEditorRegion;
pub use views::settings::SettingsCategory;
pub use views::shell::{
    BuilderShellRegion, NotwigUi, SHELL_BOTTOM_HEIGHT, SHELL_TOP_HEIGHT, SIDEBAR_WIDTH,
};
pub use waveform::{AudioWaveform, WaveformCache};
pub use widgets::format_beats;
pub use widgets::icons::Icon;

pub(crate) use views::{arranger, settings, shell};
pub(crate) use widgets::{drop_target, form, icons, theme, timeline};

/// Installs the shared theme and fonts before the first frame is painted.
pub fn configure(ctx: &egui::Context) {
    widgets::theme::apply(ctx);
}

#[doc(hidden)]
pub mod test_api {
    pub use crate::fine_drag::test_api as fine_drag;
    pub use crate::line_editor::test_api as line_editor;
    pub use crate::views::audio_editor::test_api as audio_editor;
    pub use crate::views::device_editor::test_api as device_editor;
    pub use crate::views::midi_editor::test_api as midi_editor;
    pub use crate::views::panel_registry::test_api as panel_registry;
    pub use crate::views::settings::test_api as settings;
    pub use crate::views::shell::test_api as shell;
    pub use crate::waveform::test_api as waveform;
    pub use crate::widgets::drop_target::test_api as drop_target;
    pub use crate::widgets::test_api as widgets;
    pub use crate::widgets::timeline::test_api as timeline;
}
