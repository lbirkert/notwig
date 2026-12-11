//! Compatibility re-exports of extension contracts from their owning modules.

pub use crate::audio_editor::{
    AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor, AudioSubEditorFrame,
    AudioSubEditorHost, AudioSubEditorResponse, AudioSubEditorSelectionActions,
    AudioWaveformColumn, AudioWaveformPreview, CurveTarget, MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS,
    MAX_AUDIO_SUB_EDITOR_TITLE_BYTES,
};
pub use crate::bottom_panel::{
    BottomPanelContext, BottomPanelDescriptor, BottomPanelDrawResponse, BottomPanelFrame,
    BottomPanelHost, MAX_BOTTOM_PANEL_TITLE_BYTES,
};
pub use crate::commands::{
    CommandContext, CommandDescriptor, CommandEdit, CommandEffect, CommandFocus, CommandId,
    CommandSelection, CommandTimeSelection, CommandUiRequest, MAX_COMMAND_CONTEXT_NOTES,
    MAX_COMMAND_CONTEXT_SLICES, MAX_COMMAND_DESCRIPTION_BYTES, MAX_COMMAND_EDITS, WhenError,
    evaluate_when, validate_when,
};
pub use crate::device_panel::DevicePanelHost;
pub use crate::device_panel::context::*;
pub use crate::device_panel::cursor::*;
pub use crate::device_panel::panel::*;
pub use crate::device_panel::panel_frame::*;
pub use crate::manifest::target;

pub const AUDIO_SUB_EDITOR_POINT: &str = "notwig.audio_editor.sub_editor";
pub const CORE_EXTENSION_ID: &str = "notwig.core";
pub const CORE_EXTENSION_NAME: &str = "Notwig Core";
pub const NOTWIG_BOTTOM_PANEL_POINT: &str = "notwig.bottom_panel";
