//! Core extension contracts for Notwig.
//!
//! This crate owns domain contracts (commands, panels, devices, editor and
//! shell points) and re-exports the Teilbar runtime primitives. It deliberately
//! has no legacy extension registry, ABI, or lifecycle of its own.

#![deny(unsafe_code)]

extern crate self as notwig_ext_api;
extern crate self as notwig_ext_core;

pub use notwig_core;
pub use notwig_ui;
pub use teilbar_ext;

pub use manifest::ExtensionCapability;
pub use notwig_core::extension_audio::{AudioSubEditorDescriptor, AudioSubEditorHost};
pub use notwig_core::extension_bottom::BottomPanelHost;
pub use notwig_core::extension_command::{
    CommandContext, CommandDescriptor, CommandEdit, CommandEffect, CommandFocus, CommandUiRequest,
    MAX_COMMAND_EDITS,
};
pub use notwig_core::{
    Color, CursorIcon, DeviceDrawContext, DeviceMeterSnapshot, DevicePanelHost, NOTE_EVENT_BYTES,
    NoteEvent, NoteKind, PanelAction, SNAP_LEVELS, SnapLevel, SnapSettings, ThemeSnapshot,
    adaptive_step, beats_to_time, decode_note_event, encode_note_event, snap_step_label, snap_time,
};
pub use notwig_core::{extension_audio, extension_bottom, extension_command};
pub use notwig_ui::palette;

pub use bitcode;
pub use egui;
pub use postcard;
pub use serde;
pub use serde_json;

pub use teilbar_ext::{
    Cx, ExtensionError, ExtensionPack, ExtensionPackConfig, LocalRuntimeCalls, SharedState, Task,
    TaskPoll, block_on,
};

pub mod app;
pub mod app_bar;
pub mod arranger;
pub mod audio_editor;
pub mod audio_editor_bottom_panel;
pub mod audio_sub_editor;
pub mod automation_editor;
pub mod bottom_panel;
pub mod clipboard;
pub mod command_palette;
pub mod commands;
pub mod config;
pub mod device;
pub mod device_browser;
pub mod device_editor;
pub mod device_panel;
pub mod dsp_load;
pub mod extension_bottom_panel;
pub mod frame;
pub mod help;
pub mod index;
pub mod legacy_device;
pub mod manifest;
pub mod midi_editor;
pub mod notifications;
pub mod panel_frame;
pub mod project_picker;
pub mod recovery;
pub mod render;
pub mod settings;
pub mod sidebar;
pub mod status;
pub mod status_bar;
pub mod top_bar;
pub mod windows;

pub use clipboard::{Clipboard, ClipboardProvider};
pub use config::{CONFIG_VERSION, DEFAULT_INDEX_URL, ExtensionConfig};
pub use device::{
    DeviceExtension, decode_device_spec, encode_device_spec, encode_note_events, param_id_for,
};
pub use index::{ExtensionIndexDevice, ExtensionIndexEntry, ExtensionIndexUrl};
pub use legacy_device::LegacyDeviceAdapter;
pub use panel_frame::{
    MAX_PANEL_FRAME_BYTES, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh,
    PanelModifiers, PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions,
    PanelVertex,
};
pub use status::{ExtensionInfo, ExtensionSettings, ExtensionStatus};

/// Core owner identity. Core registrations use the same point ids as packages.
pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.core",
    name: "Notwig Core",
    author: "notwig",
};

pub use app::{App, AppEp};
pub use app_bar::{AppBar, AppBarEp};
pub use arranger::{Arranger, ArrangerEp};
pub use audio_editor::{AudioEditor, AudioEditorEp};
pub use audio_editor_bottom_panel::{AudioEditorBottomPanel, AudioEditorBottomPanelEp};
pub use audio_sub_editor::{AudioSubEditor, AudioSubEditorEp};
pub use automation_editor::{AutomationEditor, AutomationEditorEp};
pub use bottom_panel::{BottomPanel, BottomPanelEp};
pub use command_palette::{CommandPalette, CommandPaletteEp};
pub use commands::{Command, CommandsEp};
pub use device_browser::{DeviceBrowser, DeviceBrowserEp};
pub use device_editor::{DeviceEditor, DeviceEditorEp};
pub use device_panel::{DevicePanel, DevicePanelEp};
pub use dsp_load::{DspLoad, DspLoadEp};
pub use extension_bottom_panel::{ExtensionBottomPanel, ExtensionBottomPanelEp};
pub use frame::{
    CoreUiStateKey, PaneDrawer, PaneDrawers, UiFrameState, core_ui_state, current_cx,
    with_core_ui_state, with_core_ui_state_ptr, with_current_cx,
};
pub use help::{Help, HelpEp};
pub use midi_editor::{MidiEditor, MidiEditorEp};
pub use notifications::{Notifications, NotificationsEp};
pub use project_picker::{ProjectPicker, ProjectPickerEp};
pub use recovery::{Recovery, RecoveryEp};
pub use render::{Render, RenderEp};
pub use settings::{Settings, SettingsEp};
pub use sidebar::{Sidebar, SidebarEp};
pub use status_bar::{StatusBar, StatusBarEp};
pub use top_bar::{TopBar, TopBarEp};
pub use windows::{Windows, WindowsEp};

/// Builds the core extension pack from each domain module's `load` method.
pub fn build(pack: &mut ExtensionPack) {
    commands::load(pack);
    app::load(pack);
    sidebar::load(pack);
    arranger::load(pack);
    audio_editor_bottom_panel::load(pack);
    audio_sub_editor::load(pack);
    bottom_panel::load(pack);
    device_panel::load(pack);
    app_bar::load(pack);
    top_bar::load(pack);
    status_bar::load(pack);
    audio_editor::load(pack);
    midi_editor::load(pack);
    device_editor::load(pack);
    automation_editor::load(pack);
    extension_bottom_panel::load(pack);
    command_palette::load(pack);
    settings::load(pack);
    help::load(pack);
    notifications::load(pack);
    dsp_load::load(pack);
    render::load(pack);
    project_picker::load(pack);
    recovery::load(pack);
    device_browser::load(pack);
    windows::load(pack);
}
