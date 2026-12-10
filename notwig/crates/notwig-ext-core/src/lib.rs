//! Core extension contracts for Notwig.
//!
//! This crate owns domain contracts (commands, panels, devices, editor and
//! shell points) and re-exports the Teilbar runtime primitives. It deliberately
//! has no legacy extension registry, ABI, or lifecycle of its own.

#![deny(unsafe_code)]

extern crate self as notwig_ext_core;
extern crate self as notwig_ext_api;

pub use notwig_core;
pub use notwig_ui;
pub use teilbar_ext;

use notwig_core::TimeMus;
pub use notwig_core::{extension_audio, extension_bottom, extension_command};
pub use notwig_core::extension_audio::{AudioSubEditorDescriptor, AudioSubEditorHost};
pub use notwig_core::extension_bottom::BottomPanelHost;
pub use notwig_core::extension_command::{
    CommandContext, CommandDescriptor, CommandEdit, CommandEffect, CommandFocus, CommandUiRequest,
    MAX_COMMAND_EDITS,
};
pub use manifest::ExtensionCapability;
pub use notwig_ui::palette;

/// Converts a beat position to a micro-beat grid value.
#[must_use]
pub fn beats_to_time(beats: f64) -> TimeMus {
    TimeMus::new((beats * 1_000_000.0).round() as i64, 1_000_000)
}

pub use bitcode;
pub use egui;
pub use postcard;
pub use serde;
pub use serde_json;

pub use teilbar_ext::{
    Cx, ExtensionError, ExtensionPack, ExtensionPackConfig, Task, TaskPoll, block_on,
};

pub mod area;
pub mod clipboard;
pub mod components;
pub mod config;
pub mod context;
pub mod cursor;
pub mod curve_selection;
pub mod device;
pub mod extension_ui;
pub mod geometry;
pub mod index;
pub mod legacy_device;
pub mod line_editor;
pub mod manifest;
pub mod note;
pub mod panel;
pub mod panel_frame;
pub mod registration;
pub mod snap;
pub mod status;
pub mod target;
pub mod timeline_grid;
pub mod ui_builder;

pub use clipboard::{Clipboard, ClipboardProvider};
pub use components::{
    DB_MAX, DB_MIN, button, divider, draw_stereo_meter, draw_stereo_meter_with_peak, dropdown,
    knob, label, section, toggle, value_drag, volume_fader,
};
pub use config::{CONFIG_VERSION, DEFAULT_INDEX_URL, ExtensionConfig};
pub use context::{DeviceDrawContext, DeviceMeterSnapshot, ThemeSnapshot};
pub use cursor::CursorIcon;
pub use device::{
    DeviceExtension, decode_device_spec, encode_device_spec, encode_note_events, param_id_for,
};
pub use geometry::Color;
pub use index::{ExtensionIndexDevice, ExtensionIndexEntry, ExtensionIndexUrl};
pub use legacy_device::LegacyDeviceAdapter;
pub use note::{NOTE_EVENT_BYTES, NoteEvent, NoteKind, decode_note_event, encode_note_event};
pub use panel::{DevicePanelHost, PanelAction};
pub use panel_frame::{
    MAX_PANEL_FRAME_BYTES, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh,
    PanelModifiers, PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions,
    PanelVertex,
};
pub use snap::{SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, snap_step_label, snap_time};
pub use status::{ExtensionInfo, ExtensionSettings, ExtensionStatus};
pub use timeline_grid::TimelineGrid;
pub use ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, UiShape, WidgetInfo, WidgetType, update_assets,
    update_assets_bytes,
};

pub mod teilbar_traits;
pub use teilbar_traits::{
    App, AppEp, Arranger, ArrangerEp, AudioEditorBottomPanel, AudioEditorBottomPanelEp,
    AudioSubEditor, AudioSubEditorEp, BottomPanel, BottomPanelEp, Command, CommandsEp, DevicePanel,
    DevicePanelEp, PACK, Sidebar, SidebarEp,
};
