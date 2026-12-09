//! Author-facing SDK for building Notwig extensions.
//!
//! An extension implements [`DeviceExtension`] for each device type,
//! [`CommandExtension`] for commands, and [`AudioSubEditorExtension`] for
//! extension-drawn audio sub-editors. It registers implementations during a
//! [`ExtensionBuilder`] load phase, optionally declares extension points in a
//! [`PreloadBuilder`] phase, and releases resources in an [`UnloadContext`]
//! phase. Each phase is annotated with `#[notwig_ext(preload)]`,
//! `#[notwig_ext(load)]`, or `#[notwig_ext(unload)]`.
//!
//! ```text
//! use notwig_ext_api::{DeviceExtension, ExtensionBuilder, notwig_ext};
//!
//! struct MyDevice;
//! impl DeviceExtension for MyDevice {
//!     fn new() -> Self { Self }
//!     fn spec() -> notwig_core::dsp::DeviceSpec { /* build the spec */ }
//!     fn draw(&mut self, ui: &mut notwig_ext_api::egui::Ui, meter: notwig_ext_api::DeviceMeterSnapshot) { /* draw */ }
//!     fn process(&mut self, samples: &mut [f32]) { /* in-place DSP */ }
//! }
//!
//! #[notwig_ext(load)]
//! pub fn load(extension: &mut ExtensionBuilder) {
//!     extension.register_device_extension(MyDevice::new());
//! }
//! ```
//!
//! The host requires an exact [`ABI_VERSION`] match. Changing an export
//! signature, wire layout, or documented contract requires bumping that value.

#![deny(unsafe_code)]

// Lets proc-macro expansions inside this crate refer to `::notwig_ext_api`.
extern crate self as notwig_contracts;
extern crate self as notwig_ext_api;

pub use legacy_device::LegacyDeviceAdapter;
pub use notwig_core::{extension_audio, extension_bottom, extension_command};

pub mod abi;
pub mod area;
pub mod arranger;
pub mod audio_editor;
pub mod audio_editor_bottom_panel;
pub mod bottom_panel;
pub mod clipboard;
pub mod command;
pub mod components;
pub mod config;
pub mod context;
pub mod cursor;
pub mod curve_selection;
pub mod device;
pub mod extension;
pub mod extension_point;
pub mod extension_ui;
pub mod geometry;
pub mod index;
pub mod legacy_device;
pub mod lifecycle;
pub mod line_editor;
pub mod manifest;
pub mod note;
pub mod panel;
pub mod panel_frame;
pub mod registration;
pub mod registry;
pub mod rpc;
pub mod runtime;
pub mod sidebar;
pub mod snap;
pub mod status;
pub mod target;
pub mod task;
pub mod timeline_grid;
pub mod ui_builder;

use notwig_core::TimeMus;

/// Converts a beat position to [`TimeMus`] on the shared micro-beat grid.
///
/// Quantizing every gesture and projection to `1e-6` beats keeps repeated
/// conversions on the same rational grid instead of accumulating denominators.
pub fn beats_to_time(beats: f64) -> TimeMus {
    TimeMus::new((beats * 1_000_000.0).round() as i64, 1_000_000)
}

pub use abi::{ABI_VERSION, AbiStatus, MAX_OUTPUT_BYTES, pack_ptr_len, unpack_ptr_len};
pub use arranger::{
    ArrangerExtension, ArrangerExtensionDispatcher, ArrangerExtensionHandle,
    ArrangerExtensionRequest, ArrangerExtensionResponse, EP_NOTWIG_ARRANGER,
};
pub use audio_editor::{
    AUDIO_SUB_EDITOR_CONTRACT, AUDIO_SUB_EDITOR_POINT, AudioSubEditorClip, AudioSubEditorContext,
    AudioSubEditorDescriptor, AudioSubEditorExtension, AudioSubEditorExtensionDispatcher,
    AudioSubEditorExtensionHandle, AudioSubEditorExtensionRequest, AudioSubEditorExtensionResponse,
    AudioSubEditorFrame, AudioSubEditorHost, AudioSubEditorResponse,
    AudioSubEditorSelectionActions, AudioWaveformColumn, AudioWaveformPreview, CurveTarget,
    EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR, MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS,
    MAX_AUDIO_SUB_EDITOR_TITLE_BYTES,
};
pub use audio_editor_bottom_panel::{
    AudioEditorBottomPanelExtension, AudioEditorBottomPanelExtensionDispatcher,
    AudioEditorBottomPanelExtensionHandle, AudioEditorBottomPanelExtensionRequest,
    AudioEditorBottomPanelExtensionResponse, EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL,
};
pub use bitcode;
pub use bottom_panel::{
    BottomPanelContext, BottomPanelDescriptor, BottomPanelExtension,
    BottomPanelExtensionDispatcher, BottomPanelExtensionHandle, BottomPanelExtensionRequest,
    BottomPanelExtensionResponse, BottomPanelFrame, BottomPanelHost, BottomPanelResponse,
    EP_NOTWIG_BOTTOM_PANEL, MAX_BOTTOM_PANEL_TITLE_BYTES,
};
pub use clipboard::{Clipboard, ClipboardProvider, EP_NOTWIG_CLIPBOARD};
pub use command::{
    COMMAND_CONTRACT, COMMAND_POINT, CommandContext, CommandDescriptor, CommandEdit, CommandEffect,
    CommandExtension, CommandExtensionDispatcher, CommandExtensionHandle, CommandExtensionRequest,
    CommandExtensionResponse, CommandFocus, CommandId, CommandSelection, CommandTimeSelection,
    CommandUiRequest, EP_COMMANDS, MAX_COMMAND_CONTEXT_NOTES, MAX_COMMAND_CONTEXT_SLICES,
    MAX_COMMAND_DESCRIPTION_BYTES, MAX_COMMAND_EDITS, WhenError, evaluate_when, validate_when,
};
pub use components::{
    DB_MAX, DB_MIN, button, divider, draw_stereo_meter, draw_stereo_meter_with_peak, dropdown,
    knob, label, section, toggle, value_drag, volume_fader,
};
pub use config::{CONFIG_VERSION, DEFAULT_INDEX_URL, ExtensionConfig};
pub use context::{DeviceDrawContext, DeviceMeterSnapshot, ThemeSnapshot};
pub use cursor::CursorIcon;
pub use egui;
pub use extension::{DeviceExtension, EP_NOTWIG_DEVICES, Extension};
pub use extension_point::{Cardinality, ExtensionPoint};
pub use geometry::Color;
pub use index::{ExtensionIndexDevice, ExtensionIndexEntry, ExtensionIndexUrl};
pub use lifecycle::{ExtensionBuilder, PreloadBuilder, UnloadContext};
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ExtensionCapability, ExtensionContribution, ExtensionDeviceDecl,
    ExtensionEntryPoint, ExtensionInclude, ExtensionManifest, ManifestError,
};
pub use note::{NOTE_EVENT_BYTES, NoteEvent, NoteKind, decode_note_event, encode_note_event};
pub use notwig_ext_macros::{notwig_ext, notwig_ext_impl, notwig_ext_trait, notwig_extension};
pub use notwig_ui::palette;
pub use panel::{DevicePanelHost, PanelAction};
pub use panel_frame::{
    MAX_PANEL_FRAME_BYTES, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh,
    PanelModifiers, PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions,
    PanelVertex,
};
pub use postcard;
pub use registration::{
    CORE_EXTENSION_ID, CORE_EXTENSION_NAME, DeviceRegistrationDescriptor, ExtensionPointDescriptor,
    ExtensionRegistrations, REGISTRATION_MANIFEST_VERSION, TypedInterfaceDescriptor,
};
pub use registry::{CoreExtensionRegistry, ExtensionContext, RegistryError};
pub use rpc::{
    ErasedExtensionInstance, ExtensionError, ExtensionInstance, ExtensionTrait, RegistrationError,
    RemoteTarget, RpcTransport, SharedRpcTransport,
};
pub use runtime::{RuntimeRequest, RuntimeResponse};
pub use serde;
pub use sidebar::{
    EP_NOTWIG_SIDEBAR, SidebarExtension, SidebarExtensionDispatcher, SidebarExtensionHandle,
    SidebarExtensionRequest, SidebarExtensionResponse,
};
pub use snap::{SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, snap_step_label, snap_time};
pub use status::{ExtensionInfo, ExtensionSettings, ExtensionStatus};
pub use task::{Cx, HostApi, HostCallRequest, HostCalls, Task, TaskPoll, block_on};
pub use teilbar_ext;
pub use timeline_grid::TimelineGrid;

pub use ui_builder::{
    AppExtension, AppExtensionDispatcher, AppExtensionHandle, AppExtensionRequest,
    AppExtensionResponse, EP_NOTWIG_APP, Response, TextState, Theme, UiAction, UiAssets, UiBuilder,
    UiCursor, UiFontAsset, UiFontFamilyAsset, UiInput, UiShape, WidgetInfo, WidgetType,
    update_assets, update_assets_bytes,
};

pub mod teilbar_traits;
pub use teilbar_traits::{
    App, AppEp, Arranger, ArrangerEp, AudioEditorBottomPanel, AudioEditorBottomPanelEp,
    AudioSubEditor, AudioSubEditorEp, BottomPanel, BottomPanelEp, Command, CommandsEp, DevicePanel,
    DevicePanelEp, PACK, Sidebar, SidebarEp,
};
