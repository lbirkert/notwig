#![forbid(unsafe_code)]
#![allow(dead_code)]

extern crate self as notwig_contracts;
extern crate self as notwig_shell;

#[cfg(feature = "app")]
pub use notwig_core::{
    AudioSubEditorSelectionActions, AudioWaveformColumn, AudioWaveformPreview, CurveTarget,
};
#[cfg(feature = "app")]
pub use notwig_ext_core::device_panel::{
    DevicePanelHost,
    context::{DeviceDrawContext, DeviceMeterSnapshot, ThemeSnapshot},
    geometry::Color,
    panel::PanelAction,
    panel_frame::{PanelEvent, PanelFrame, PanelInput, PanelModifiers, PanelPointerButton},
};
#[cfg(feature = "app")]
pub use notwig_ext_core::extensions::target;
#[cfg(feature = "app")]
pub use notwig_ext_core::{
    AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor, AudioSubEditorHost,
    BottomPanelContext, BottomPanelFrame, BottomPanelHost, CORE_EXTENSION_ID, CommandContext,
    CommandDescriptor, CommandEffect, CommandFocus, CommandSelection, CommandTimeSelection,
    CommandUiRequest, CursorIcon, ExtensionCapability, ExtensionIndexDevice,
    ExtensionIndexDeviceView, ExtensionIndexEntry, ExtensionIndexEntryView, ExtensionIndexUrl,
    ExtensionIndexUrlView, ExtensionInfo, ExtensionInfoView, ExtensionStatus, ExtensionStatusView,
    MAX_COMMAND_CONTEXT_NOTES, MAX_COMMAND_CONTEXT_SLICES, NOTWIG_BOTTOM_PANEL_POINT,
    RecoveryCandidateView, RecoveryView,
};
#[cfg(feature = "app")]
pub use notwig_ext_core::{evaluate_when, validate_when};

#[cfg(feature = "app")]
pub const EP_NOTWIG_BOTTOM_PANEL: &str = NOTWIG_BOTTOM_PANEL_POINT;

#[cfg(feature = "app")]
pub mod panel_frame {
    pub use notwig_ext_core::device_panel::panel_frame::*;
}

#[cfg(feature = "app")]
pub use crate::widgets::timeline_grid::TimelineGrid;

#[cfg(feature = "app")]
pub(crate) mod automation;
mod clipboard;
#[cfg(feature = "app")]
mod commands;
#[cfg(feature = "app")]
mod compat;
#[cfg(any(feature = "app", feature = "extension-ui"))]
pub mod extension_ui;
#[cfg(feature = "app")]
mod intent;
#[cfg(feature = "app")]
mod runtime;
#[cfg(feature = "app")]
mod state;
mod to_shell;
#[cfg(feature = "app")]
mod views;
#[cfg(feature = "app")]
pub mod waveform;
#[cfg(any(feature = "app", feature = "extension-ui"))]
mod widgets;

pub mod components;
mod fine_drag;
pub mod palette;

pub use components::{
    DB_MAX, DB_MIN, button, divider, draw_stereo_meter, draw_stereo_meter_with_peak, dropdown,
    format_db, format_param, knob, label, section, toggle, value_drag, volume_fader,
};

#[cfg(feature = "app")]
pub(crate) use views::{arranger, settings, shell};
#[cfg(feature = "app")]
pub(crate) use widgets::{drop_target, form, icons, theme, timeline};

#[cfg(feature = "app")]
pub use clipboard::Clipboard;
#[cfg(feature = "app")]
pub use commands::{CommandRegistry, KeyChord, ShortcutCommand, Shortcuts};
#[cfg(feature = "app")]
pub use intent::{DropAudioTarget, ExportBitDepth, ExportFormat, ExportOptions, UiIntent};
#[cfg(feature = "app")]
pub use runtime::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioInputView, AudioSettingsValue, AudioSettingsView, DspAnalysisView,
    MAX_AUDIO_BLOCK_SIZE, MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY, MeterValues, PluginEntry,
    ProjectPickerAction, ProjectPickerView, RecentProjectView, RecordingTakeView, RuntimeView,
};
#[cfg(feature = "app")]
pub use shell::NotwigUi;
#[cfg(feature = "app")]
pub use views::extensions::{
    App, AppBar, AppBarKey, AppKey, Arranger, ArrangerKey, AudioEditor, AudioEditorKey,
    AutomationEditor, AutomationEditorKey, CommandPalette, CommandPaletteKey, CoreApp, CoreAppBar,
    CoreArranger, CoreAudioEditor, CoreAutomationEditor, CoreCommandPalette, CoreDeviceBrowser,
    CoreDeviceEditor, CoreDspLoad, CoreExtensionBottomPanel, CoreHelp, CoreMidiEditor,
    CoreNotifications, CoreOverlays, CoreProjectPicker, CoreRender, CoreSettings, CoreSidebar,
    CoreStatusBar, CoreTopBar, CoreWindows, DeviceBrowser, DeviceBrowserKey, DeviceEditor,
    DeviceEditorKey, DspLoad, DspLoadKey, ExtensionBottomPanel, ExtensionBottomPanelKey, Help,
    HelpKey, MidiEditor, MidiEditorKey, Notifications, NotificationsKey, Overlays, OverlaysKey,
    ProjectPicker, ProjectPickerKey, Render, RenderKey, Settings, SettingsKey, Sidebar, SidebarKey,
    StatusBar, StatusBarKey, TopBar, TopBarKey, UI_PACK, Windows, WindowsKey, build_ui,
};

#[cfg(feature = "app")]
/// Installs the shared theme and fonts before the first frame is painted.
pub fn configure(ctx: &egui::Context) {
    theme::apply(ctx);
}
#[cfg(feature = "app")]
pub use state::{
    EditFocus, Notification, NotificationKind, OpenedEditor, Selection, UiState, Viewport,
};
#[cfg(feature = "app")]
pub use views::arranger::ClipDrag;
#[cfg(feature = "app")]
pub use views::arranger::edit::{clamp_node_shift, paste_target};
#[cfg(feature = "app")]
pub use views::audio_editor::{AudioSubEditor, ClipEditorState, ClipLane};
#[cfg(feature = "app")]
pub use views::midi_editor::MidiEditorState;
#[cfg(feature = "app")]
pub use views::settings::SettingsCategory;
#[cfg(feature = "app")]
pub use waveform::{AudioWaveform, WaveformCache};
#[cfg(feature = "app")]
pub use widgets::icons::Icon;
#[cfg(feature = "app")]
pub use widgets::{
    SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, format_beats, snap_step_label, snap_time,
};

#[cfg(feature = "app")]
#[doc(hidden)]
pub mod test_api {
    pub use crate::fine_drag::test_api as fine_drag;
    pub use crate::shell::test_api as shell;
    pub use crate::views::audio_editor::test_api as audio_editor;
    pub use crate::views::device_editor::test_api as device_editor;
    pub use crate::views::midi_editor::test_api as midi_editor;
    pub use crate::views::panel_registry::test_api as panel_registry;
    pub use crate::views::settings::test_api as settings;
    pub use crate::waveform::test_api as waveform;
    pub use crate::widgets::drop_target::test_api as drop_target;
    pub use crate::widgets::line_editor::test_api as line_editor;
    pub use crate::widgets::test_api as widgets;
    pub use crate::widgets::timeline::test_api as timeline;
}

pub use to_shell::to_shell_intents;
