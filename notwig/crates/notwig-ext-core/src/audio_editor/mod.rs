//! Audio editor extension definition.
//!
//! The extension draws the audio editor directly.

use crate::PACK;
use crate::state::{AppUiState, TransportView};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_core::ProjectDoc;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use teilbar::prelude::*;

use crate::audio_editor::geometry::{edge_preview_range, finish_slice_drag};
use crate::audio_editor::state::{ClipEdge, ClipEdgeDrag, SliceDrag, SliceDragMode};

/// Guest-leaf key prefix for an extension audio sub-editor.
pub const AUDIO_SUB_EDITOR_LEAF_PREFIX: &str = "notwig.core.audio_sub_editor:";
const HEADER_WIDTH: f32 = 120.0;
const RULER_HEIGHT: f32 = 38.0;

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
/// the document, runtime and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditor;

impl AudioEditor for CoreAudioEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::take::<crate::state::TransportView>(cx);
        let waveforms = crate::state::take::<notwig_ui::waveform::WaveformCache>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &transport, &waveforms, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        crate::state::store(cx, ui_state.editors);
        Ok(result)
    }
}

impl crate::audio_editor_bottom_panel::AudioEditorBottomPanel for CoreAudioEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::take::<crate::state::TransportView>(cx);
        let waveforms = crate::state::take::<notwig_ui::waveform::WaveformCache>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &transport, &waveforms, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        crate::state::store(cx, ui_state.editors);
        Ok(result)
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
pub(crate) mod state;

pub use model::ClipLane;
pub use state::{AudioSubEditor, ClipEditorState};

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreAudioEditor {
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        waveforms: &notwig_ui::waveform::WaveformCache,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        let Some(mut editor) = state.editors.clip_editor.take() else {
            return ui;
        };
        let Some(clip) = doc.arranger.clips.get(&editor.clip_id).cloned() else {
            state.editors.clip_editor = Some(editor);
            return ui;
        };
        let ClipPayload::Audio(audio) = &clip.payload else {
            state.editors.clip_editor = Some(editor);
            return ui;
        };
        let mut audio = audio.clone();
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let origin = ui.min_rect().min;
        ui.paint_rect_filled(Rect::from_min_size(origin, size), theme.panel_light, 0.0);
        let header_rect = Rect::from_min_size(origin, vec2(HEADER_WIDTH.min(width), height));
        let ruler_rect = Rect::from_min_size(
            Pos2::new(header_rect.right(), origin.y),
            vec2((width - header_rect.width()).max(1.0), RULER_HEIGHT),
        );
        let mut header_ui = ui.child_at(header_rect);
        header_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, header_rect.size()),
            theme.panel_light,
            0.0,
        );
        ui_scope!(header_ui.column(4.0, Padding::same(6.0)), {
            for surface in AudioSubEditor::ALL {
                let selected = editor.sub_editor == surface;
                let label = if selected {
                    format!("> {}", surface.label())
                } else {
                    surface.label().to_owned()
                };
                if ui
                    .button_with_id(format!("audio.sub_editor.{}", surface.label()), label)
                    .pressed()
                {
                    editor.sub_editor = surface;
                }
            }
            if let Some(id) = editor.sub_editor.extension_id() {
                let label = format!("> {id}");
                let _ = ui.button_with_id(format!("audio.sub_editor.{id}"), label);
            }
        });
        ui.overlay(header_ui, header_rect);
        let mut ruler_ui = ui.child_at(ruler_rect);
        if let Some(beat) = draw_audio_ruler(
            &mut ruler_ui,
            &editor,
            doc,
            &clip,
            transport,
            ruler_rect,
            &theme,
        ) {
            state.emit(crate::shell::intent::UiIntent::SetPlayStart(beat));
        }
        ui.overlay(ruler_ui, ruler_rect);

        let wave_height = (height - RULER_HEIGHT - 56.0).max(60.0);
        let wave_rect = Rect::from_min_size(
            Pos2::new(origin.x + header_rect.width(), origin.y + RULER_HEIGHT),
            vec2((width - header_rect.width()).max(1.0), wave_height),
        );
        let mut wave = ui.child_at(wave_rect);
        wave.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, wave_rect.size()),
            theme.panel,
            0.0,
        );
        draw_wave_columns(&mut wave, waveforms, &audio, wave_rect, &theme);

        let map = doc.tempo_map();
        let ppb = editor.viewport.pixels_per_beat.max(0.001);
        let snap = state.timeline.snap;
        let grid = snap.step(ppb, doc.meta.bar_length());
        let duration = (clip.range.end.as_f64() - clip.range.start.as_f64()).max(f64::EPSILON);
        editor.viewport.start = editor
            .viewport
            .start
            .clamp(clip.range.start, clip.range.end);
        let view_start = editor.viewport.start;
        let pointer = ui.input().pointer_pos;
        let press_origin = ui.input().pointer_press_origin;
        let pointer_released = ui.input().pointer_released;
        let pointer_pressed = ui.input().pointer_pressed;
        let pointer_down = ui.input().pointer_down;
        let additive = ui.input().command || ui.input().shift;
        let bypass = ui.input().alt;
        if !editor.sub_editor.is_curve() {
            let input = ui.input();
            let command = input.command || input.ctrl;
            let copy = input.pressed_keys.contains(&egui::Key::C);
            let cut = input.pressed_keys.contains(&egui::Key::X);
            let paste = input.pressed_keys.contains(&egui::Key::V);
            let duplicate = input.pressed_keys.contains(&egui::Key::D);
            let delete = input.key_delete || input.key_backspace;
            let select_all = input.key_select_all;
            let selected: Vec<notwig_core::sequencer::AudioSlice> = audio
                .slices
                .iter()
                .filter(|slice| editor.selected.contains(&slice.id))
                .cloned()
                .collect();
            let mut next_slices = audio.slices.clone();
            let mut next_selection = None;
            let mut changed = false;
            if command && (copy || cut) && !selected.is_empty() {
                editor.slice_clipboard.clone_from(&selected);
                if cut {
                    let ids = selected.iter().map(|slice| slice.id).collect::<Vec<_>>();
                    next_slices.retain(|slice| !ids.contains(&slice.id));
                    editor.selected.clear();
                    changed = true;
                }
            }
            if command && paste && !editor.slice_clipboard.is_empty() {
                let anchor = transport.playhead.max(clip.range.start);
                let first = editor
                    .slice_clipboard
                    .iter()
                    .map(|slice| slice.start)
                    .min()
                    .unwrap_or(anchor);
                let shift = anchor - first;
                let mut pasted = Vec::with_capacity(editor.slice_clipboard.len());
                for mut slice in editor.slice_clipboard.clone() {
                    slice.id = notwig_core::SliceId::from_uuid(uuid::Uuid::new_v4());
                    slice.start = slice.start + shift;
                    pasted.push(slice);
                }
                next_selection = Some(pasted.iter().map(|slice| slice.id).collect::<Vec<_>>());
                next_slices.extend(pasted);
                changed = true;
            }
            if command && duplicate && !selected.is_empty() {
                let mut duplicated = Vec::with_capacity(selected.len());
                for mut slice in selected.iter().cloned() {
                    slice.id = notwig_core::SliceId::from_uuid(uuid::Uuid::new_v4());
                    slice.start = slice.start + notwig_core::TimeMus::new(1, 1);
                    duplicated.push(slice);
                }
                next_selection = Some(duplicated.iter().map(|slice| slice.id).collect::<Vec<_>>());
                next_slices.extend(duplicated);
                changed = true;
            }
            if command && select_all {
                editor.select_all(next_slices.iter().map(|slice| slice.id));
            }
            if delete && !editor.selected.is_empty() {
                let ids = editor.selected.iter().copied().collect::<Vec<_>>();
                next_slices.retain(|slice| !ids.contains(&slice.id));
                editor.selected.clear();
                changed = true;
            }
            if changed {
                audio.slices = next_slices;
                if let Some(selection) = next_selection {
                    editor.select_all(selection);
                }
                state.emit(crate::shell::intent::UiIntent::SetClipSlices {
                    clip_id: editor.clip_id,
                    slices: audio.slices.clone(),
                });
            }
        }
        let handle_width = 6.0;
        let start_handle = Rect::from_min_max(
            Pos2::new(wave_rect.left() - handle_width, wave_rect.top()),
            Pos2::new(wave_rect.left(), wave_rect.bottom()),
        );
        let end_handle = Rect::from_min_max(
            Pos2::new(wave_rect.right(), wave_rect.top()),
            Pos2::new(wave_rect.right() + handle_width, wave_rect.bottom()),
        );
        let mut edge_handles = wave.child_at(Rect::from_min_size(
            Pos2::new(wave_rect.left() - handle_width, wave_rect.top()),
            vec2(handle_width, wave_rect.height()),
        ));
        edge_handles.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, start_handle.size()),
            UiColor::rgba(255, 208, 122, 40),
            0.0,
        );
        edge_handles.set_min_size(start_handle.size());
        wave.overlay(edge_handles, start_handle);
        let mut edge_handles = wave.child_at(Rect::from_min_size(
            Pos2::new(wave_rect.right(), wave_rect.top()),
            vec2(handle_width, wave_rect.height()),
        ));
        edge_handles.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, end_handle.size()),
            UiColor::rgba(255, 208, 122, 40),
            0.0,
        );
        edge_handles.set_min_size(end_handle.size());
        wave.overlay(edge_handles, end_handle);
        if pointer.is_some_and(|pos| start_handle.contains(pos) || end_handle.contains(pos)) {
            ui.set_cursor_icon(teilbar_ui::UiCursor::ResizeHorizontal);
        }
        if pointer_pressed
            && editor.edge_drag.is_none()
            && let Some(pos) = pointer
            && (start_handle.contains(pos) || end_handle.contains(pos))
        {
            editor.edge_drag = Some(ClipEdgeDrag {
                edge: if start_handle.contains(pos) {
                    ClipEdge::Start
                } else {
                    ClipEdge::End
                },
                start_pointer: pos,
                origin: clip.range,
            });
        }
        let ppb_wave = wave_rect.width() / duration as f32;
        if let Some(drag) = editor.edge_drag
            && pointer_down
            && let Some(pos) = pointer
            && let Some(preview) = edge_preview_range(drag, pos, ppb_wave, grid, bypass)
        {
            let x_for = |time: notwig_core::TimeMus| {
                let ratio = ((time.as_f64() - view_start.as_f64()) / duration).clamp(0.0, 1.0);
                wave_rect.left() + wave_rect.width() * ratio as f32
            };
            let (from, to) = match drag.edge {
                ClipEdge::Start => (x_for(clip.range.start), x_for(preview.start)),
                ClipEdge::End => (x_for(preview.end), x_for(clip.range.end)),
            };
            let rect = Rect::from_min_max(
                Pos2::new(from.min(to), wave_rect.top()),
                Pos2::new(from.max(to), wave_rect.bottom()),
            );
            let mut preview_ui = wave.child_at(rect);
            preview_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                UiColor::rgba(255, 208, 122, 36),
                0.0,
            );
            wave.overlay(preview_ui, rect);
        }

        if !editor.sub_editor.is_curve() && editor.edge_drag.is_none() {
            for slice in &audio.slices {
                let start =
                    (slice.start.as_f64() - view_start.as_f64()).clamp(0.0, duration) / duration;
                let slice_duration = f64::from(
                    (slice
                        .source_end_sample
                        .saturating_sub(slice.source_start_sample)
                        + slice.silent_prefix_samples) as f32,
                ) / f64::from(doc.meta.sample_rate.0.max(1));
                let slice_beats = slice_duration * doc.meta.tempo_bpm / 60.0;
                let slice_width = (slice_beats / duration).clamp(0.0, 1.0);
                let x0 = wave_rect.width() * start as f32;
                let x1 = (x0 + wave_rect.width() * slice_width as f32).max(x0 + 4.0);
                let body = Rect::from_min_max(
                    Pos2::new(wave_rect.left() + x0, wave_rect.top()),
                    Pos2::new(
                        wave_rect.left() + x1.min(wave_rect.width()),
                        wave_rect.bottom(),
                    ),
                );
                let selected = editor.selected.contains(&slice.id);
                let mut slice_ui = wave.child_at(body);
                slice_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, body.size()),
                    if selected {
                        UiColor::rgba(255, 208, 122, 36)
                    } else {
                        UiColor::rgba(255, 255, 255, 6)
                    },
                    2.0,
                );
                let response =
                    wave.overlay_with_response(slice_ui, body, format!("audio.slice.{}", slice.id));
                if response.pressed() {
                    editor.select_node(slice.id, additive);
                }
                if pointer_pressed
                    && let Some(origin) = press_origin
                    && body.contains(origin)
                {
                    let mode = if (origin.x - body.left()).abs() < 5.0 {
                        SliceDragMode::TrimStart
                    } else if (origin.x - body.right()).abs() < 5.0 {
                        SliceDragMode::TrimEnd
                    } else {
                        SliceDragMode::Move
                    };
                    editor.drag = Some(SliceDrag {
                        slice_id: slice.id,
                        mode,
                        origin_pointer: origin,
                        origin_start: slice.start,
                        origin_source_start: slice.source_start_sample,
                        origin_source_end: slice.source_end_sample,
                        origin_silent_prefix: slice.silent_prefix_samples,
                    });
                }
                let marker_rect = Rect::from_min_size(
                    Pos2::new(wave_rect.left() + x0, wave_rect.top()),
                    vec2(1.0, wave_rect.height()),
                );
                let mut marker = wave.child_at(marker_rect);
                marker.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, marker_rect.size()),
                    theme.text_muted,
                    0.0,
                );
                wave.overlay(marker, marker_rect);
                let end_marker = Rect::from_min_size(
                    Pos2::new(
                        wave_rect.left() + x1.min(wave_rect.width()) - 3.0,
                        wave_rect.top(),
                    ),
                    vec2(3.0, wave_rect.height()),
                );
                let mut end_ui = wave.child_at(end_marker);
                end_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, end_marker.size()),
                    theme.selection,
                    0.0,
                );
                wave.overlay(end_ui, end_marker);
            }
        }

        if editor.sub_editor.extension_id().is_some() {
            let wave_size = wave_rect.size();
            let leaf = wave.child_at(Rect::from_min_size(Pos2::ZERO, wave_size));
            wave.overlay(leaf, Rect::from_min_size(Pos2::ZERO, wave_size));
        }

        let mut curve_consumed = false;
        if editor.sub_editor.is_curve() {
            let mut gain_points = audio
                .gain_curve
                .as_ref()
                .map(|curve| curve.points().to_vec())
                .unwrap_or_default();
            let value_min = -48.0f64;
            let value_span = 60.0f64;
            let x_of = |time: notwig_core::TimeMus| {
                let ratio = ((time.as_f64() - view_start.as_f64()) / duration).clamp(0.0, 1.0);
                wave_rect.left() + wave_rect.width() * ratio as f32
            };
            let y_of = |value: f64| {
                let value = ((value.clamp(value_min, 12.0) - value_min) / value_span) as f32;
                wave_rect.top() + (1.0 - value) * wave_rect.height()
            };
            let x_to_time = |x: f32| {
                let ratio = f64::from((x - wave_rect.left()) / wave_rect.width().max(1.0));
                crate::shell::beats_to_time(view_start.as_f64() + ratio * duration)
            };
            let y_to_value = |y: f32| {
                value_min
                    + (1.0 - f64::from((y - wave_rect.top()) / wave_rect.height().max(1.0)))
                        * value_span
            };

            let mut commit = false;
            let mut preview = false;
            if editor.sub_editor == AudioSubEditor::Gain {
                let local_pointer = pointer.map(|pos| pos - wave_rect.min.to_vec2());
                let mut hit = None;
                if let Some(local) = local_pointer {
                    hit = gain_points.iter().enumerate().find_map(|(index, point)| {
                        let center = Pos2::new(
                            x_of(point.time) - wave_rect.left(),
                            y_of(point.value) - wave_rect.top(),
                        );
                        (center.distance(local) <= 9.0).then_some(index)
                    });
                }
                let double_clicked = if pointer_pressed
                    && let Some(pos) = pointer
                    && wave_rect.contains(pos)
                {
                    let now = ui.input().time;
                    let double = editor
                        .curve_last_click
                        .is_some_and(|(time, last)| now - time < 0.35 && last.distance(pos) < 5.0);
                    editor.curve_last_click = Some((now, pos));
                    double
                } else {
                    false
                };
                if pointer_pressed
                    && let Some(pos) = pointer
                    && wave_rect.contains(pos)
                    && hit.is_none()
                {
                    if !additive {
                        editor.curve_selection.clear();
                    }
                    if double_clicked {
                        let time = notwig_ext_core::snap_time(x_to_time(pos.x), grid, bypass)
                            .clamp(clip.range.start, clip.range.end);
                        gain_points.push(notwig_core::CurvePoint::new(
                            time,
                            y_to_value(pos.y).clamp(value_min, 12.0),
                        ));
                        curve_consumed = true;
                        commit = true;
                    }
                }
                if pointer_pressed && let Some(index) = hit {
                    if additive {
                        if !editor.curve_selection.remove(&index) {
                            editor.curve_selection.insert(index);
                        }
                    } else if !editor.curve_selection.contains(&index) {
                        editor.curve_selection.clear();
                        editor.curve_selection.insert(index);
                    }
                    if let Some(pos) = pointer {
                        editor.curve_drag = Some(crate::audio_editor::state::CurveDrag {
                            last: pos,
                            time_span: duration,
                            value_span,
                        });
                    }
                }
                if let Some(pos) = pointer
                    && let Some(drag) = editor.curve_drag.as_ref()
                {
                    let local = pos - wave_rect.min.to_vec2();
                    let last = drag.last - wave_rect.min.to_vec2();
                    let delta_time = f64::from(local.x - last.x)
                        / f64::from(wave_rect.width().max(1.0))
                        * drag.time_span;
                    let delta_value = -f64::from(local.y - last.y)
                        / f64::from(wave_rect.height().max(1.0))
                        * drag.value_span;
                    if delta_time != 0.0 || delta_value != 0.0 {
                        let selection = editor.curve_selection.clone();
                        for index in selection {
                            let Some(point) = gain_points.get_mut(index) else {
                                continue;
                            };
                            let proposed = point.time + crate::shell::beats_to_time(delta_time);
                            let snapped = notwig_ext_core::snap_time(proposed, grid, bypass)
                                .clamp(clip.range.start, clip.range.end);
                            point.time = snapped;
                            point.value = (point.value + delta_value).clamp(value_min, 12.0);
                        }
                        preview = true;
                    }
                    if let Some(drag) = editor.curve_drag.as_mut() {
                        drag.last = pos;
                    }
                }
                if pointer_released && editor.curve_drag.take().is_some() {
                    commit = true;
                }
                if ui.input().key_delete && !editor.curve_selection.is_empty() {
                    let selection = editor.curve_selection.clone();
                    gain_points = gain_points
                        .into_iter()
                        .enumerate()
                        .filter(|(index, _)| !selection.contains(index))
                        .map(|(_, point)| point)
                        .collect();
                    editor.curve_selection.clear();
                    commit = true;
                }
                let input = ui.input();
                let (left, right, up, down) = (
                    input.key_left,
                    input.key_right,
                    input.key_up,
                    input.key_down,
                );
                let delta_time = i32::from(right) - i32::from(left);
                let delta_value = f64::from(i32::from(up) - i32::from(down));
                if (delta_time != 0 || delta_value != 0.0) && !editor.curve_selection.is_empty() {
                    let step = if delta_time < 0 {
                        notwig_core::TimeMus::zero() - grid
                    } else {
                        grid
                    };
                    let selection = editor.curve_selection.clone();
                    for index in selection {
                        let Some(point) = gain_points.get_mut(index) else {
                            continue;
                        };
                        point.time = (point.time + step).clamp(clip.range.start, clip.range.end);
                        point.value = (point.value + delta_value).clamp(value_min, 12.0);
                    }
                    commit = true;
                }
            }
            let curve = if gain_points.is_empty() {
                None
            } else {
                notwig_core::Curve::from_points(gain_points.clone()).ok()
            };
            if preview && let Some(curve) = &curve {
                state.emit(crate::shell::intent::UiIntent::PreviewClipGainCurve {
                    clip_id: editor.clip_id,
                    curve: Some(curve.clone()),
                });
            }
            if commit {
                audio.gain_curve.clone_from(&curve);
                state.emit(crate::shell::intent::UiIntent::SetClipGainCurve {
                    clip_id: editor.clip_id,
                    curve,
                });
            }
            let display = gain_points
                .iter()
                .map(|point| Pos2::new(x_of(point.time), y_of(point.value)))
                .collect::<Vec<_>>();
            if display.len() > 1 {
                wave.paint_line(display.clone(), theme.accent, 1.5, wave_rect.size());
            } else {
                let anchor = y_of(0.0);
                wave.paint_line(
                    vec![
                        Pos2::new(wave_rect.left(), anchor),
                        Pos2::new(wave_rect.right(), anchor),
                    ],
                    UiColor::rgba(255, 255, 255, 18),
                    1.0,
                    wave_rect.size(),
                );
            }
            for (index, point) in gain_points.iter().enumerate() {
                let selected = editor.curve_selection.contains(&index);
                wave.paint_circle(
                    Pos2::new(x_of(point.time), y_of(point.value)),
                    if selected { 5.0 } else { 4.0 },
                    Some(if selected {
                        theme.selection
                    } else {
                        theme.text
                    }),
                    Some((theme.panel, 1.0)),
                    wave_rect.size(),
                );
            }
        }

        let beat_at = |x: f32| {
            let ratio = f64::from((x - wave_rect.left()) / wave_rect.width().max(1.0));
            view_start + notwig_ext_core::beats_to_time(ratio * duration)
        };
        if pointer_pressed
            && editor.drag.is_none()
            && editor.edge_drag.is_none()
            && !curve_consumed
            && let Some(pos) = pointer
            && wave_rect.contains(pos)
        {
            editor.range_start = Some(beat_at(pos.x));
        }
        if let Some(start) = editor.range_start
            && pointer_down
            && let Some(pos) = pointer
            && wave_rect.contains(pos)
        {
            let current = beat_at(pos.x);
            let x_for = |time: notwig_core::TimeMus| {
                let ratio = (time.as_f64() - view_start.as_f64()).clamp(0.0, duration) / duration;
                wave_rect.left() + wave_rect.width() * ratio as f32
            };
            let from = x_for(start).clamp(wave_rect.left(), wave_rect.right());
            let to = x_for(current).clamp(wave_rect.left(), wave_rect.right());
            let (from, to) = (from.min(to), from.max(to));
            if to > from {
                let rect = Rect::from_min_max(
                    Pos2::new(from, wave_rect.top()),
                    Pos2::new(to, wave_rect.bottom()),
                );
                let mut selection = wave.child_at(rect);
                selection.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgba(120, 160, 255, 40),
                    0.0,
                );
                wave.overlay(selection, rect);
            }
        }
        if pointer_released && let Some(start) = editor.range_start.take() {
            let end = pointer.map_or(start, |pos| beat_at(pos.x));
            if let Ok(range) = notwig_core::RangeMus::new(start.min(end), start.max(end)) {
                editor.bar_selection = Some(range);
            }
        }

        if pointer_released && let Some(drag) = editor.edge_drag.take() {
            let pos = pointer.unwrap_or(drag.start_pointer);
            if let Some(range) = edge_preview_range(drag, pos, ppb_wave, grid, bypass) {
                state.emit(crate::shell::intent::UiIntent::SetClipRange {
                    clip_id: editor.clip_id,
                    range,
                });
            }
        }

        if !editor.sub_editor.is_curve()
            && pointer_released
            && let Some(drag) = editor.drag.take()
        {
            let slices = audio.slices.clone();
            finish_slice_drag(
                state,
                &mut editor,
                &mut audio,
                slices,
                drag,
                pointer,
                &map,
                bypass,
                clip.range,
                ppb,
                grid,
            );
        }

        let ruler_rect = Rect::from_min_size(
            Pos2::new(wave_rect.left(), wave_rect.bottom() + 2.0),
            vec2(wave_rect.width(), 16.0),
        );
        let mut ruler = ui.child_at(ruler_rect);
        ruler.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, ruler_rect.size()),
            theme.panel_light,
            0.0,
        );
        let bar_length = doc.meta.bar_length();
        let bar = bar_length.as_f64().max(f64::EPSILON);
        let view_end = view_start.as_f64() + duration;
        let first_bar = (view_start.as_f64() / bar).floor() as i64;
        let last_bar = (view_end / bar).ceil() as i64;
        for index in first_bar..=last_bar {
            let beat = index as f64 * bar;
            let x = ((beat - view_start.as_f64()) / duration) as f32 * wave_rect.width();
            if x < 0.0 || x > wave_rect.width() {
                continue;
            }
            ruler.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, 16.0)],
                theme.grid_strong,
                1.0,
                ruler_rect.size(),
            );
            let mut label = ruler.child_at(Rect::from_min_size(
                Pos2::new(x + 2.0, 1.0),
                vec2(28.0, 12.0),
            ));
            label.label_with_style(
                format!("{}", index + 1),
                UiTextStyle {
                    font: UiFont::proportional(9.0),
                    color: theme.text_muted,
                },
            );
            ruler.overlay(
                label,
                Rect::from_min_size(Pos2::new(x + 2.0, 1.0), vec2(28.0, 12.0)),
            );
        }
        let mark = |ruler: &mut UiBuilder, range: notwig_core::RangeMus, color: UiColor| {
            let from = (range.start.as_f64() - view_start.as_f64()) / duration;
            let to = (range.end.as_f64() - view_start.as_f64()) / duration;
            let x0 = (from as f32 * wave_rect.width()).clamp(0.0, wave_rect.width());
            let x1 = (to as f32 * wave_rect.width()).clamp(0.0, wave_rect.width());
            if x1 > x0 {
                let rect = Rect::from_min_size(Pos2::new(x0, 0.0), vec2(x1 - x0, 16.0));
                let mut band = ruler.child_at(rect);
                band.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, rect.size()), color, 0.0);
                ruler.overlay(band, rect);
            }
        };
        if let Some(selection) = editor.bar_selection {
            mark(&mut ruler, selection, UiColor::rgba(120, 160, 255, 70));
        }
        if let Some(range) = doc.transport.loop_range
            && doc.transport.loop_enabled
        {
            mark(&mut ruler, range, UiColor::rgba(255, 208, 122, 50));
        }
        let playhead_x = ((transport.playhead.as_f64() - view_start.as_f64()) / duration) as f32
            * wave_rect.width();
        if (0.0..=wave_rect.width()).contains(&playhead_x) {
            ruler.paint_line(
                vec![Pos2::new(playhead_x, 0.0), Pos2::new(playhead_x, 16.0)],
                theme.playhead,
                2.0,
                ruler_rect.size(),
            );
        }
        if pointer_pressed
            && let Some(pos) = pointer
            && ruler_rect.contains(pos)
        {
            let ratio = f64::from((pos.x - ruler_rect.left()) / ruler_rect.width().max(1.0));
            let beat = crate::shell::beats_to_time(view_start.as_f64() + ratio * duration);
            state.emit(crate::shell::intent::UiIntent::SetPlayStart(beat));
        }
        ui.overlay(ruler, ruler_rect);

        let controls_rect = Rect::from_min_size(
            Pos2::new(wave_rect.left(), ruler_rect.bottom() + 2.0),
            vec2(wave_rect.width(), 16.0),
        );
        let mut controls = ui.child_at(controls_rect);
        ui_scope!(controls.row(6.0, Padding::ZERO), {
            let mut snap_enabled = state.timeline.snap.enabled;
            let _ = notwig_ui::widgets::checkbox(
                controls,
                "audio.snap.enabled",
                "Snap",
                &mut snap_enabled,
            );
            state.timeline.snap.enabled = snap_enabled;
            let snap_label = notwig_ext_core::snap_step_label(grid, bar_length);
            if controls
                .button_with_id("audio.snap.level", snap_label)
                .pressed()
            {
                let snap = &mut state.timeline.snap;
                if snap.adaptive {
                    snap.adaptive = false;
                    snap.level = notwig_ext_core::SNAP_LEVELS[0];
                } else if let Some(index) = notwig_ext_core::SNAP_LEVELS
                    .iter()
                    .position(|level| *level == snap.level)
                {
                    if index + 1 < notwig_ext_core::SNAP_LEVELS.len() {
                        snap.level = notwig_ext_core::SNAP_LEVELS[index + 1];
                    } else {
                        snap.adaptive = true;
                    }
                } else {
                    snap.adaptive = true;
                }
            }
            if controls.button_with_id("audio.scroll.left", "◀").pressed() {
                editor.viewport.start = (editor.viewport.start - bar_length).max(clip.range.start);
            }
            if controls.button_with_id("audio.scroll.right", "▶").pressed() {
                editor.viewport.start = (editor.viewport.start + bar_length).min(clip.range.end);
            }
            controls.label_with_style(
                format!("{:.1}", view_start.as_f64()),
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: theme.text_muted,
                },
            );
        });
        ui.overlay(controls, controls_rect);

        ui.overlay(wave, wave_rect);
        state.editors.clip_editor = Some(editor);
        ui
    }
}

/// Compatibility name for the inlined drawing helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuilderAudioEditorRegion;

impl BuilderAudioEditorRegion {
    pub fn draw(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        waveforms: &notwig_ui::waveform::WaveformCache,
        ui: UiBuilder,
    ) -> UiBuilder {
        CoreAudioEditor.draw_region(state, doc, transport, waveforms, ui)
    }
}

fn draw_audio_ruler(
    ui: &mut UiBuilder,
    editor: &ClipEditorState,
    doc: &ProjectDoc,
    clip: &notwig_core::ClipEntity,
    transport: &TransportView,
    rect: Rect,
    theme: &Theme,
) -> Option<TimeMus> {
    ui.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        theme.panel_light,
        0.0,
    );
    let ppb = editor.viewport.pixels_per_beat.max(0.001);
    let start = editor.viewport.start.as_f64();
    let bar_length = doc.meta.bar_length().as_f64();
    let first_bar = (start / bar_length).floor().max(0.0) as u64;
    let mut bar = first_bar;
    loop {
        let x = ((bar as f64 * bar_length - start) as f32) * ppb;
        if x > rect.width() {
            break;
        }
        if x >= 0.0 {
            ui.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, rect.height())],
                theme.grid,
                1.0,
                rect.size(),
            );
            ui.paint_text(
                Pos2::new(x + 3.0, rect.height() - 14.0),
                format!("{}", bar + 1),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color: theme.text_muted,
                },
            );
        }
        bar += 1;
        if bar > first_bar + 4096 {
            break;
        }
    }
    let x_of = |time: TimeMus| ((time.as_f64() - start) as f32 * ppb).clamp(0.0, rect.width());
    if let Some(selection) = editor.bar_selection {
        let x0 = x_of(selection.start);
        let x1 = x_of(selection.end);
        if x1 > x0 {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(x0, 0.0), vec2(x1 - x0, rect.height())),
                UiColor::rgba(255, 210, 120, 34),
                0.0,
            );
        }
    }
    if doc.transport.loop_enabled
        && let Some(range) = doc.transport.loop_range
    {
        let x0 = x_of(range.start);
        let x1 = x_of(range.end);
        if x1 > x0 {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(x0, 4.0), vec2(x1 - x0, rect.height() - 8.0)),
                UiColor::rgba(66, 69, 77, 220),
                2.0,
            );
        }
    }
    let clip_start = x_of(clip.range.start);
    let clip_end = x_of(clip.range.end);
    if clip_start > 0.0 {
        ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(clip_start, rect.height())),
            UiColor::rgba(0, 0, 0, 90),
            0.0,
        );
    }
    if clip_end < rect.width() {
        ui.paint_rect_filled(
            Rect::from_min_size(
                Pos2::new(clip_end, 0.0),
                vec2(rect.width() - clip_end, rect.height()),
            ),
            UiColor::rgba(0, 0, 0, 90),
            0.0,
        );
    }
    let play_start = x_of(transport.play_start);
    ui.paint_line(
        vec![
            Pos2::new(play_start, rect.height() * 0.5),
            Pos2::new(play_start, rect.height()),
        ],
        theme.text,
        1.0,
        rect.size(),
    );
    let playhead = x_of(transport.playhead);
    ui.paint_line(
        vec![Pos2::new(playhead, 0.0), Pos2::new(playhead, rect.height())],
        theme.playhead,
        1.5,
        rect.size(),
    );

    let response_id = ui.next_auto_id();
    let response = ui.interact_at(response_id, rect, notwig_ui::Sense::CLICK_AND_DRAG);
    if (response.clicked() || response.dragged())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        return Some(editor.viewport.x_to_beat(pointer.x, rect.left()));
    }
    None
}

fn draw_wave_columns(
    wave: &mut UiBuilder,
    waveforms: &notwig_ui::waveform::WaveformCache,
    audio: &notwig_core::sequencer::AudioClipData,
    wave_rect: Rect,
    theme: &Theme,
) {
    let Some(waveform) = waveforms.get(&audio.asset_id) else {
        return;
    };
    let frames = audio
        .source_end_sample
        .saturating_sub(audio.source_start_sample)
        .max(1);
    let half = wave_rect.height() * 0.45;
    let center_y = wave_rect.height() * 0.5;
    let columns = (wave_rect.width() / 3.0).max(1.0) as u32;
    for index in 0..columns {
        let t0 = f64::from(index) / f64::from(columns);
        let t1 = f64::from(index + 1) / f64::from(columns);
        let start = audio.source_start_sample + (t0 * frames as f64) as u64;
        let end = audio.source_start_sample + (t1 * frames as f64) as u64;
        let (min, max) = crate::shell::waveform::test_api::range_peak(waveform, start, end);
        let x = index as f32 * 3.0;
        let rect = Rect::from_min_size(
            Pos2::new(wave_rect.left() + x, wave_rect.top()),
            vec2(1.0, wave_rect.height()),
        );
        let mut line = wave.child_at(rect);
        let top = center_y - max.clamp(-1.0, 1.0) * half;
        let bottom = center_y - min.clamp(-1.0, 1.0) * half;
        line.paint_line(
            vec![Pos2::new(0.0, top), Pos2::new(0.0, bottom)],
            theme.accent,
            1.0,
            vec2(1.0, wave_rect.height()),
        );
        wave.overlay(line, rect);
    }
}
