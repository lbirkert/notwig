//! Extension contract types shared by hosts and packages.

pub mod extension_audio;
pub mod extension_audio_view;
pub mod extension_bottom;
pub mod extension_command;
pub mod extension_panel;
pub mod extension_target;

pub use extension_target as target;

pub use extension_audio::{
    AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor, AudioSubEditorFrame,
    AudioSubEditorHost, AudioSubEditorResponse, MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS,
    MAX_AUDIO_SUB_EDITOR_TITLE_BYTES,
};
pub use extension_audio_view::{
    AudioSubEditorSelectionActions, AudioWaveformColumn, AudioWaveformPreview, CurveTarget,
};
pub use extension_bottom::{
    BottomPanelContext, BottomPanelDescriptor, BottomPanelFrame, BottomPanelHost,
    BottomPanelResponse,
};
pub use extension_command::{
    CommandContext, CommandDescriptor, CommandEdit, CommandEffect, CommandFocus, CommandId,
    CommandSelection, CommandTimeSelection, CommandUiRequest, MAX_COMMAND_CONTEXT_NOTES,
    MAX_COMMAND_CONTEXT_SLICES, MAX_COMMAND_DESCRIPTION_BYTES, MAX_COMMAND_EDITS, WhenError,
    evaluate_when, validate_when,
};
pub use extension_panel::context::*;
pub use extension_panel::cursor::*;
pub use extension_panel::panel::*;
pub use extension_panel::panel_frame::*;

pub const AUDIO_SUB_EDITOR_POINT: &str = "notwig.audio_editor.sub_editor";
pub const CORE_EXTENSION_ID: &str = "notwig.core";
pub const CORE_EXTENSION_NAME: &str = "Notwig Core";
pub const NOTWIG_BOTTOM_PANEL_POINT: &str = "notwig.bottom_panel";
