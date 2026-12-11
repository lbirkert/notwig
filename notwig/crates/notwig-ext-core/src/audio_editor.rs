//! Audio editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;

pub(crate) mod region;
use teilbar::prelude::*;

/// Draws the audio editor.
#[teilbar_ext_trait]
pub trait AudioEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the audio editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, AudioEditor, count = 1)]
pub struct AudioEditorEp;

/// Core implementation: draws the audio editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditor;

impl AudioEditor for CoreAudioEditor {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(region::BuilderAudioEditorRegion.draw(state, ui)))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the audio editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorEp);
    pack.adds(AudioEditorEp, || CoreAudioEditor);
}

pub use notwig_core::{
    AudioSubEditorSelectionActions, AudioWaveformColumn, AudioWaveformPreview, CurveTarget,
};

use notwig_core::sequencer::{AudioClipData, AudioSlice};
use notwig_core::{ClipId, CurvePoint, RangeMus, TimeMus, TrackId};
use serde::{Deserialize, Serialize};

use crate::commands::CommandEffect;
use crate::device_panel::context::ThemeSnapshot;
use crate::device_panel::panel_frame::{PanelFrame, PanelInput};

/// Contract id and major version for audio-editor sub-editor contributions.
pub const AUDIO_SUB_EDITOR_CONTRACT: &str = "notwig.audio_editor.sub_editor@1";
/// Maximum length of a sub-editor title.
pub const MAX_AUDIO_SUB_EDITOR_TITLE_BYTES: usize = 64;
/// Maximum number of points carried by one sub-editor clipboard update.
pub const MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS: usize = 4096;

/// Resolved audio-editor sub-editor supplied by an extension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSubEditorDescriptor {
    /// Stable contribution id.
    pub id: String,
    /// Selector title.
    pub title: String,
    /// Selector category used for ordering.
    pub category: String,
    /// Category-local order. Lower values appear first.
    #[serde(default)]
    pub order: i32,
    /// Owning extension id.
    pub extension_id: Option<String>,
}

impl AudioSubEditorDescriptor {
    /// Returns the stable descriptor id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the selector title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }
}

/// Postcard-safe snapshot of an audio clip's editable fields.
///
/// The canonical [`AudioClipData`] uses optional-field serialization defaults
/// that are not round-trippable in postcard. This mirror always encodes every
/// field and converts back to the canonical type for edits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSubEditorClip {
    /// Source asset.
    pub asset_id: notwig_core::AssetId,
    /// First source sample shown by the clip.
    pub source_start_sample: u64,
    /// One past the last source sample shown by the clip.
    pub source_end_sample: u64,
    /// Clip gain in dB.
    pub gain_db: notwig_core::Db,
    /// Time-varying gain offset in dB.
    pub gain_curve: Option<notwig_core::Curve>,
    /// Time-varying stereo pan in `-1..=1`.
    pub pan_curve: Option<notwig_core::Curve>,
    /// Fade-in length in samples.
    pub fade_in_samples: u64,
    /// Fade-out length in samples.
    pub fade_out_samples: u64,
    /// Fade curve shape.
    pub fade_shape: notwig_core::sequencer::FadeShape,
    /// Audio slices.
    pub slices: Vec<AudioSlice>,
    /// Whether slices drive playback.
    pub slices_enabled: bool,
}

impl From<AudioClipData> for AudioSubEditorClip {
    fn from(audio: AudioClipData) -> Self {
        Self {
            asset_id: audio.asset_id,
            source_start_sample: audio.source_start_sample,
            source_end_sample: audio.source_end_sample,
            gain_db: audio.gain_db,
            gain_curve: audio.gain_curve,
            pan_curve: audio.pan_curve,
            fade_in_samples: audio.fade_in_samples,
            fade_out_samples: audio.fade_out_samples,
            fade_shape: audio.fade_shape,
            slices: audio.slices,
            slices_enabled: audio.slices_enabled,
        }
    }
}

impl From<&AudioClipData> for AudioSubEditorClip {
    fn from(audio: &AudioClipData) -> Self {
        Self {
            asset_id: audio.asset_id,
            source_start_sample: audio.source_start_sample,
            source_end_sample: audio.source_end_sample,
            gain_db: audio.gain_db,
            gain_curve: audio.gain_curve.clone(),
            pan_curve: audio.pan_curve.clone(),
            fade_in_samples: audio.fade_in_samples,
            fade_out_samples: audio.fade_out_samples,
            fade_shape: audio.fade_shape,
            slices: audio.slices.clone(),
            slices_enabled: audio.slices_enabled,
        }
    }
}

impl AudioSubEditorClip {
    /// Converts the snapshot back to canonical clip data.
    #[must_use]
    pub fn into_audio_clip_data(self) -> AudioClipData {
        AudioClipData {
            asset_id: self.asset_id,
            source_start_sample: self.source_start_sample,
            source_end_sample: self.source_end_sample,
            gain_db: self.gain_db,
            gain_curve: self.gain_curve,
            pan_curve: self.pan_curve,
            fade_in_samples: self.fade_in_samples,
            fade_out_samples: self.fade_out_samples,
            fade_shape: self.fade_shape,
            slices: self.slices,
            slices_enabled: self.slices_enabled,
        }
    }
}

/// Bounded audio-editor state supplied to an extension-drawn sub-editor.
///
/// The guest receives this serialized before each draw and must not retain it.
/// The context carries a snapshot, not the project document. Edits are returned
/// in [`CommandEffect`] and only applied after the host validates the revision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSubEditorContext {
    /// Contribution id of the active sub-editor.
    pub editor_id: String,
    /// Document revision at snapshot time.
    pub revision: u64,
    /// Active audio clip.
    pub clip_id: ClipId,
    /// Track that owns the clip.
    pub track_id: TrackId,
    /// Clip range on the arranger timeline.
    pub clip_range: RangeMus,
    /// Current audio clip snapshot, including slices and host-owned curves.
    pub clip: AudioSubEditorClip,
    /// Selected slices copied from the current clip.
    #[serde(default)]
    pub selected_slices: Vec<AudioSlice>,
    /// Optional time selection in clip-local musical time.
    #[serde(default)]
    pub time_selection: Option<RangeMus>,
    /// Current playhead.
    pub playhead: TimeMus,
    /// Active loop range, when looping is enabled.
    #[serde(default)]
    pub loop_range: Option<RangeMus>,
    /// Project tempo in BPM.
    pub tempo_bpm: f64,
    /// Engine sample rate.
    pub sample_rate: u32,
    /// Whether snapping is currently enabled.
    pub snap_enabled: bool,
    /// Current snap grid step.
    pub grid: TimeMus,
    /// Bar length for timeline mapping.
    pub bar_length: TimeMus,
    /// Beat length for timeline mapping.
    pub beat_length: TimeMus,
    /// Clip-editor viewport start.
    pub viewport_start: TimeMus,
    /// Clip-editor horizontal zoom.
    pub pixels_per_beat: f32,
    /// Panel width in points.
    pub width: f32,
    /// Panel height in points.
    pub height: f32,
    /// Host-rendered waveform underlay columns.
    #[serde(default)]
    pub waveform: AudioWaveformPreview,
    /// Resolved selection gestures for this frame.
    #[serde(default)]
    pub actions: AudioSubEditorSelectionActions,
    /// Shared curve clipboard points.
    #[serde(default)]
    pub clipboard: Vec<CurvePoint>,
    /// Active host theme.
    pub theme: ThemeSnapshot,
    /// Pointer, keyboard, and focus snapshot for the panel path.
    #[serde(default)]
    pub input: PanelInput,
}

/// One validated extension-drawn audio sub-editor frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSubEditorFrame {
    /// Tessellated guest UI.
    pub panel: PanelFrame,
    /// Host-owned edits requested by this frame.
    pub effect: CommandEffect,
    /// Points to publish to the shared curve clipboard.
    #[serde(default)]
    pub clipboard: Option<Vec<CurvePoint>>,
}

/// Result returned by one extension sub-editor draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSubEditorResponse {
    /// Host-owned edits requested by this frame.
    pub effect: CommandEffect,
    /// Points to publish to the shared curve clipboard.
    #[serde(default)]
    pub clipboard: Option<Vec<CurvePoint>>,
}

impl Default for AudioSubEditorResponse {
    fn default() -> Self {
        Self {
            effect: CommandEffect::None,
            clipboard: None,
        }
    }
}

impl AudioSubEditorResponse {
    /// Returns a response with no edits.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }
}

impl From<CommandEffect> for AudioSubEditorResponse {
    fn from(effect: CommandEffect) -> Self {
        Self {
            effect,
            clipboard: None,
        }
    }
}

impl AudioSubEditorFrame {
    /// Validates the panel payload and edit budget.
    pub fn validate(&self) -> Result<(), String> {
        self.panel
            .validate()
            .map_err(|error| format!("invalid sub-editor frame: {error}"))?;
        self.effect
            .validate_limits()
            .map_err(|error| format!("sub-editor {error}"))?;
        if self
            .clipboard
            .as_ref()
            .is_some_and(|points| points.len() > MAX_AUDIO_SUB_EDITOR_CLIPBOARD_POINTS)
        {
            return Err("sub-editor clipboard has too many points".into());
        }
        Ok(())
    }
}

/// Host-side sink for extension-drawn audio sub-editors.
pub trait AudioSubEditorHost {
    /// Draws the sub-editor identified by `editor_id` for one audio clip.
    ///
    /// Implementations should retain guest instances keyed by
    /// `(context.clip_id, editor_id)` so switching clips does not destroy view
    /// state. Returning `None` tells the host to draw its fallback placeholder.
    fn draw_audio_sub_editor(
        &mut self,
        editor_id: &str,
        context: &AudioSubEditorContext,
    ) -> Option<AudioSubEditorFrame>;
}

pub(crate) mod geometry;
pub(crate) mod model;
pub(crate) mod panel;
pub(crate) mod state;

pub use model::ClipLane;
pub use state::{AudioSubEditor, ClipEditorState};
