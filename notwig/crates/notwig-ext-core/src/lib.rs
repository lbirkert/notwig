//! Core extension contracts for Notwig.
//!
//! This crate owns domain contracts (commands, panels, devices, editor and
//! shell points) and re-exports the Teilbar runtime primitives. It deliberately
//! has no legacy extension registry, ABI, or lifecycle of its own.

#![deny(unsafe_code)]
// Extension trait methods are async by contract; their bodies are often
// synchronous. Keeping the bodies free of fake awaits is intentional.
#![allow(clippy::unused_async_trait_impl)]

extern crate self as notwig_ext_api;
extern crate self as notwig_ext_core;

pub use device_panel::DeviceDrawContext;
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
pub use postcard;
pub use serde;
pub use serde_json;

pub use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig, LocalRuntimeCalls,
    SharedState, Task, TaskPoll, block_on,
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
pub mod command_palette_drawer;
pub mod commands;
pub mod config;
pub mod device;
pub mod device_browser;
pub mod device_editor;
pub mod device_panel;
pub mod drag_drop;
pub mod draw_helpers;
pub mod help_drawer;
pub mod host_context;
pub mod selection;
pub mod shortcuts;

pub mod dsp_load;
pub mod extension_bottom_panel;
pub mod extensions;
pub mod shell;
pub mod splash;
pub use shell::*;
pub use state::{AppStateData, AppStateEp, AppStateExtension, CoreAppState};
pub mod state;

pub mod info;

pub mod automation;

pub use extensions::target;
pub mod help;
pub mod index;
pub mod legacy_device;
pub mod manifest;
pub mod midi_editor;
pub mod notifications;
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

pub use app::{
    APP_BAR_HEIGHT, AUDIO_EDITOR_HEIGHT, AUTOMATION_EDITOR_HEIGHT, App, AppEp, CoreApp,
    DEVICE_EDITOR_HEIGHT, EXTENSION_PANEL_HEIGHT, MIDI_EDITOR_HEIGHT, SHELL_BOTTOM_HEIGHT,
    SHELL_TOP_HEIGHT, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT, TOP_BAR_HEIGHT, settings_category_label,
    settings_nav_item,
};
pub use app_bar::{AppBar, AppBarEp, CoreAppBar};
pub use arranger::{Arranger, ArrangerEp, CoreArranger};
pub use audio_editor::{AudioEditor, AudioEditorEp, CoreAudioEditor};
pub use audio_editor_bottom_panel::{AudioEditorBottomPanel, AudioEditorBottomPanelEp};
pub use audio_sub_editor::{AudioSubEditor, AudioSubEditorEp};
pub use automation_editor::{AutomationEditor, AutomationEditorEp, CoreAutomationEditor};
pub use bottom_panel::{BottomPanel, BottomPanelEp};
pub use command_palette::{CommandPalette, CommandPaletteEp, CoreCommandPalette};
pub use commands::{Command, CommandsEp};
pub use device_browser::{DeviceBrowser, DeviceBrowserEp};
pub use device_editor::{CoreDeviceEditor, DeviceEditor, DeviceEditorEp};
pub use device_panel::{DevicePanel, DevicePanelEp};
pub use dsp_load::{DspLoad, DspLoadEp};
pub use extension_bottom_panel::{
    CoreExtensionBottomPanel, ExtensionBottomPanel, ExtensionBottomPanelEp,
};
pub use host_context::{HostUiContext, HostUiFrame};

/// Runs a core-extension draw body with the latest application state and the
/// host-published frame context. State is read and written through
/// [`AppStateEp`]; no borrowed host pointer crosses the extension boundary.
#[macro_export]
macro_rules! with_app_state {
    ($cx:expr, |$state:ident| $body:block) => {{
        let mut __app_data = $cx.extension($crate::AppStateEp).get().await?;
        let __host = $cx
            .state::<$crate::HostUiContext>()
            .ok_or_else(|| $crate::ExtensionError::new("host UI context missing"))?;
        let __result = __host
            .with_frame(|__frame| -> Result<_, $crate::ExtensionError> {
                let mut __core = $crate::state::CoreUiState {
                    ui: &mut __app_data,
                    doc: &__frame.doc,
                    runtime: &__frame.runtime,
                    ctx: &__frame.ctx,
                };
                let $state = &mut __core;
                $body
            })
            .ok_or_else(|| $crate::ExtensionError::new("host UI frame missing"))??;
        $cx.extension($crate::AppStateEp).set(__app_data).await?;
        __result
    }};
}

/// Like [`with_app_state`], but does not write the state back. Use this for
/// read-only snapshots; child panes remain responsible for their own updates.
#[macro_export]
macro_rules! with_app_state_read {
    ($cx:expr, |$state:ident| $body:block) => {{
        let mut __app_data = $cx.extension($crate::AppStateEp).get().await?;
        let __host = $cx
            .state::<$crate::HostUiContext>()
            .ok_or_else(|| $crate::ExtensionError::new("host UI context missing"))?;
        __host
            .with_frame(|__frame| -> Result<_, $crate::ExtensionError> {
                let mut __core = $crate::state::CoreUiState {
                    ui: &mut __app_data,
                    doc: &__frame.doc,
                    runtime: &__frame.runtime,
                    ctx: &__frame.ctx,
                };
                let $state = &mut __core;
                $body
            })
            .ok_or_else(|| $crate::ExtensionError::new("host UI frame missing"))??
    }};
}
pub use help::{Help, HelpEp};
pub use midi_editor::{CoreMidiEditor, MidiEditor, MidiEditorEp};
pub use notifications::{Notifications, NotificationsEp};
pub use project_picker::{ProjectPicker, ProjectPickerEp};
pub use recovery::{Recovery, RecoveryEp};
pub use render::{Render, RenderEp};
pub use settings::{Settings, SettingsEp};
pub use sidebar::{CoreSidebar, Sidebar, SidebarEp};
pub use status_bar::{CoreStatusBar, StatusBar, StatusBarEp};
pub use top_bar::{CoreTopBar, TopBar, TopBarEp};
pub use windows::{CoreWindows, Windows, WindowsEp};

/// Common Notwig and Teilbar types for extension authors and host code.
///
/// Import this instead of repeating long flat re-export lists. It builds on
/// the Teilbar extension prelude and adds Notwig's domain contracts.
pub mod prelude {
    pub use teilbar_ext::prelude::*;

    pub use crate::{
        CORE_EXTENSION_ID, CORE_EXTENSION_NAME, ExtensionError, ExtensionPack, PACK, SharedState,
        Task, block_on, notwig_core, notwig_ui, palette,
    };
}

/// Builds the core extension pack from each domain module's `load` method.
pub fn build(pack: &mut ExtensionPack) {
    commands::load(pack);
    state::load(pack);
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
