//! Core extension contracts for Notwig.
//!
//! This crate owns domain contracts (commands, panels, devices, editor and
//! shell points) and re-exports the Teilbar runtime primitives.

#![deny(unsafe_code)]

extern crate self as notwig_ext_api;
extern crate self as notwig_ext_core;

extern crate notwig_ui as teilbar_ui;

pub use notwig_core;
pub use notwig_core::AudioWaveformColumn;
pub use notwig_core::{AudioSubEditorSelectionActions, AudioWaveformPreview, CurveTarget};
pub use notwig_core::{
    Color, NOTE_EVENT_BYTES, NoteEvent, NoteKind, SNAP_LEVELS, SnapLevel, SnapSettings,
    adaptive_step, beats_to_time, decode_note_event, encode_note_event, snap_step_label, snap_time,
};
pub use notwig_ui;
pub use teilbar_ext;
pub use teilbar_ui::panel as panel_frame;
pub use teilbar_ui::panel::ThemeSnapshot;

pub use extensions::{
    AUDIO_SUB_EDITOR_POINT, AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor,
    AudioSubEditorFrame, AudioSubEditorHost, AudioSubEditorResponse, BottomPanelContext,
    BottomPanelDescriptor, BottomPanelDrawResponse, BottomPanelFrame, BottomPanelHost,
    CORE_EXTENSION_ID, CORE_EXTENSION_NAME, CommandContext, CommandDescriptor, CommandEdit,
    CommandEffect, CommandFocus, CommandId, CommandSelection, CommandTimeSelection,
    CommandUiRequest, CursorIcon, DeviceMeterSnapshot, DevicePanelHost,
    MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS, MAX_AUDIO_SUB_EDITOR_TITLE_BYTES,
    MAX_COMMAND_CONTEXT_NOTES, MAX_COMMAND_CONTEXT_SLICES, MAX_COMMAND_DESCRIPTION_BYTES,
    MAX_COMMAND_EDITS, NOTWIG_BOTTOM_PANEL_POINT, WhenError, evaluate_when, validate_when,
};
pub use manifest::ExtensionCapability;
pub use notwig_ui::palette;

pub use bitcode;
pub use egui;
pub use serde;
pub use serde_json;

pub use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig, StateStore,
};

pub mod audio_editor;
pub mod audio_sub_editor;
pub mod bottom_panel;
pub mod clipboard;
pub mod commands;
pub mod config;
pub mod device;
pub mod device_panel;
pub mod extensions;
pub mod index;
pub mod intent;
pub mod legacy_device;
pub mod manifest;
pub mod shortcut_command;
pub mod state;
pub mod status;

pub use audio_sub_editor::{AudioSubEditor, AudioSubEditorKey};
pub use bottom_panel::{BottomPanel, BottomPanelKey};
pub use clipboard::{Clipboard, ClipboardProvider};
pub use commands::{Command, CommandKey};
pub use config::{CONFIG_VERSION, DEFAULT_INDEX_URL, ExtensionConfig};
pub use device::{
    DeviceExtension, decode_device_spec, encode_device_spec, encode_note_events, param_id_for,
};
pub use device_panel::{DeviceDrawContext, DevicePanel, DevicePanelKey};
pub use index::{ExtensionIndexDevice, ExtensionIndexEntry, ExtensionIndexUrl};
pub use intent::{DropAudioTarget, ExportBitDepth, ExportFormat, ExportOptions, UiIntent};
pub use legacy_device::LegacyDeviceAdapter;
pub use notwig_ui::waveform::{AudioWaveform, WaveformCache};
pub use shortcut_command::ShortcutCommand;
pub use state::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioFilesView, AudioInputView, AudioSettingsValue, AudioSettingsView,
    DspAnalysisView, EngineView, ExtensionIconsView, ExtensionIndexDeviceView,
    ExtensionIndexEntryView, ExtensionIndexUrlView, ExtensionIndexView, ExtensionInfoView,
    ExtensionStatusView, ExtensionsView, MAX_AUDIO_BLOCK_SIZE,
    MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY, MeterValues, MetersView, PluginEntry,
    ProjectPickerAction, ProjectPickerView, ProjectRuntimeView, RecentProjectView,
    RecordingTakeView, RecordingTakesView, RecoveryCandidateView, RecoveryView, TransportView,
};
pub use status::{ExtensionInfo, ExtensionSettings, ExtensionStatus};
pub use teilbar_ui::panel::{
    MAX_PANEL_FRAME_BYTES, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh,
    PanelModifiers, PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions,
    PanelVertex,
};

/// Core owner identity. Core registrations use the same point ids as packages.
pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "notwig.core",
    name: "Notwig Core",
    author: "notwig",
};

pub mod prelude {
    pub use teilbar_ext::prelude::*;

    pub use crate::{
        CORE_EXTENSION_ID, CORE_EXTENSION_NAME, ExtensionError, ExtensionPack, PACK, StateStore,
        notwig_core, notwig_ui, palette,
    };
}

/// Builds the core extension pack from each domain module's `load` method.
pub fn build(pack: &mut ExtensionPack) {
    commands::load(pack);
    state::load(pack);
    audio_sub_editor::load(pack);
    bottom_panel::load(pack);
    device_panel::load(pack);
}
