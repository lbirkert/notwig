#![forbid(unsafe_code)]

pub mod apply;
pub mod automation;
pub mod clipboard;
pub mod curve;
pub mod curve_selection;
pub mod domain;
pub mod dsp;
pub mod edit;
pub mod extension_audio;
pub mod extension_audio_view;
pub mod extension_bottom;
pub mod extension_command;
pub mod extension_panel;
pub mod extension_target;
pub mod note;
pub use extension_target as target;
pub mod ids;
pub mod protocol;
pub mod selection;
pub mod sequencer;
pub mod snap;
pub mod time;
pub mod tracks;

pub use apply::{ApplyOutcome, ApplyResult, apply, apply_in_place, finalize};
pub use automation::{AutomationLane, AutomationState, AutomationTarget, TrackParam};
pub use clipboard::{ClipLane, Clipboard};
pub use curve::{Curve, CurvePoint, MAX_CURVATURE, MIN_CURVATURE, shape_ratio};
pub use domain::{
    AssetEntry, AssetIndex, AssetKind, AudioAssetBuffer, DeviceChain, DeviceInstance, DeviceKind,
    Meta, ParamValue, ProjectDoc, SCHEMA_VERSION, SoloContext, StateBlobRef, TransportDoc,
};
pub const AUDIO_SUB_EDITOR_POINT: &str = "notwig.audio_editor.sub_editor";
pub const CORE_EXTENSION_ID: &str = "notwig.core";
pub const CORE_EXTENSION_NAME: &str = "Notwig Core";
pub const NOTWIG_BOTTOM_PANEL_POINT: &str = "notwig.bottom_panel";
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
pub use extension_panel::context::DeviceMeterSnapshot;
pub use extension_panel::context::*;
pub use extension_panel::cursor::*;
pub use extension_panel::panel::DevicePanelHost;
pub use extension_panel::panel::*;
pub use extension_panel::panel_frame::PanelFrame;
pub use extension_panel::panel_frame::*;
pub use ids::{
    AssetId, AutomationLaneId, ClipId, DeviceChainId, DeviceId, Entity, Id, NoteId, ParamId,
    SendId, SliceId, TrackId,
};
pub use note::*;
pub use protocol::{
    AffectedSet, Command, CommandPayload, DocChange, EngineEffect, EngineMsg, PlanHandle,
    PlaybackSchedule, Query, QueryResult, RtEvent, StateDelta,
};
pub use selection::{
    ArrangerSelection, AudioSelection, AutomationSelection, CurveSelection, EditorSelection,
    MidiSelection, ProjectSelection, SelectionGroup, TimeSelection,
};
pub use sequencer::{
    ArrangerState, AudioClipData, ClipEntity, ClipKind, ClipPayload, ExprValue, FadeShape, Lane,
    MidiClipData, NoteEntity,
};
pub use snap::*;
pub use time::{
    Color, Db, GainLinear, Hz, Norm01, Pan, RangeMus, Rational, SampleRate, SchemaVersion,
    Semitones, TempoMap, TimeAudio, TimeMus, beats_to_time,
};
pub use tracks::{
    AudioInputRef, Connection, MixerState, MonitorMode, RoutingGraph, Send as TrackSend,
    SignalType, Track, TrackForest, TrackIO, TrackKind, TrackOutput,
};

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    #[error("invalid command: {reason}")]
    InvalidCommand { reason: String },
    #[error("not found: {id}")]
    NotFound { id: String },
    #[error("duplicate id: {id}")]
    DuplicateId { id: String },
    #[error("validation failed: {reason}")]
    ValidationFailed { reason: String },
    #[error("conflict: {reason}")]
    Conflict { reason: String },
    #[error("unsupported: {reason}")]
    Unsupported { reason: String },
}
