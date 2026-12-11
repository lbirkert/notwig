use egui::Rect;
use notwig_core::AudioWaveformPreview;
use notwig_core::sequencer::{AudioClipData, AudioSlice};
use notwig_core::{ProjectDoc, TimeMus};
use notwig_ext_core::{
    AudioSubEditorClip, AudioSubEditorContext, AudioSubEditorDescriptor, AudioWaveformColumn,
    CommandEffect,
};

use crate::shell::intent::UiIntent;
use crate::shell::runtime::RuntimeView;
use crate::shell::shell::AppUiState;
use crate::shell::state::Viewport;
use crate::shell::theme;
use crate::shell::timeline::TimelineGrid;
use crate::shell::views::device_editor::panel_render::{paint_panel_frame_keyed, panel_input};
use crate::shell::views::device_editor::theme_snapshot;
use crate::shell::waveform::WaveformGain;

use super::model::editor_slices;

impl AppUiState {
    #[allow(clippy::too_many_arguments)]
    fn extension_audio_sub_editor(
        &mut self,
        ctx: &egui::Context,
        painter: &egui::Painter,
        state: &super::state::ClipEditorState,
        clip: &notwig_core::ClipEntity,
        audio: &AudioClipData,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        snap: crate::shell::widgets::SnapSettings,
        grid: TimeMus,
        timeline_grid: TimelineGrid,
        lanes: Rect,
        editor: &AudioSubEditorDescriptor,
        slices: &[AudioSlice],
        focused: bool,
    ) {
        let input = panel_input(ctx, lanes, lanes.size(), focused);
        let actions = if focused
            && self.edit_focus == crate::shell::state::EditFocus::ClipEditor
            && self.shortcut_editor.capture.is_none()
        {
            let (copy, cut, paste) = self.shortcuts.copy_cut_paste_pressed(ctx);
            notwig_ext_core::AudioSubEditorSelectionActions {
                copy,
                cut,
                paste,
                duplicate: self
                    .shortcuts
                    .was_pressed(ctx, crate::shell::commands::ShortcutCommand::Duplicate),
                delete: self
                    .shortcuts
                    .was_pressed(ctx, crate::shell::commands::ShortcutCommand::Delete),
                select_all: self
                    .shortcuts
                    .was_pressed(ctx, crate::shell::commands::ShortcutCommand::SelectAll),
                paste_at: state
                    .bar_selection
                    .map_or(runtime.playhead, |range| range.start)
                    - clip.range.start,
            }
        } else {
            notwig_ext_core::AudioSubEditorSelectionActions::default()
        };
        let clipboard = match &runtime.clipboard {
            crate::shell::Clipboard::Curve(points) => points.clone(),
            _ => Vec::new(),
        };
        let context = AudioSubEditorContext {
            editor_id: editor.id.clone(),
            revision: doc.revision,
            clip_id: state.clip_id,
            track_id: clip.track_id,
            clip_range: clip.range,
            clip: AudioSubEditorClip::from(audio),
            selected_slices: slices
                .iter()
                .filter(|slice| state.selected.contains(&slice.id))
                .cloned()
                .collect(),
            time_selection: state
                .bar_selection
                .and_then(|range| super::geometry::local_range(clip, range)),
            playhead: runtime.playhead,
            loop_range: if doc.transport.loop_enabled {
                doc.transport.loop_range
            } else {
                None
            },
            tempo_bpm: doc.meta.tempo_bpm,
            sample_rate: doc.meta.sample_rate.value(),
            snap_enabled: snap.enabled,
            grid,
            bar_length: doc.meta.bar_length(),
            beat_length: doc.meta.beat_length(),
            viewport_start: state.viewport.start,
            pixels_per_beat: state.viewport.pixels_per_beat,
            width: lanes.width(),
            height: lanes.height(),
            waveform: waveform_preview(
                audio,
                clip,
                runtime,
                &doc.tempo_map(),
                timeline_grid,
                lanes,
            ),
            actions,
            clipboard,
            theme: theme_snapshot(),
            input,
        };
        let key = format!("audio-sub-editor:{}:{}", state.clip_id, editor.id);
        let frame = self
            .audio_sub_editor_host
            .as_mut()
            .and_then(|host| host.draw_audio_sub_editor(&editor.id, &context));
        let Some(frame) = frame else {
            paint_audio_sub_editor_placeholder(painter, lanes);
            return;
        };
        paint_panel_frame_keyed(self, ctx, painter, &key, &frame.panel, lanes);
        if focused {
            self.extension_panel_keyboard = true;
        }
        if let Some(points) = frame.clipboard {
            ctx.copy_text("notwig-clipboard".into());
            self.emit(UiIntent::SetClipboard(crate::shell::Clipboard::Curve(
                points,
            )));
        }
        if !matches!(frame.effect, CommandEffect::None) {
            self.emit(UiIntent::ApplyExtensionEffect {
                revision: context.revision,
                effect: frame.effect,
            });
        }
    }

    /// Paints an extension audio sub-editor inside a builder guest-leaf rectangle.
    pub(crate) fn audio_sub_editor_leaf(
        &mut self,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
        clip_id: notwig_core::ClipId,
        editor_id: &str,
        rect: Rect,
    ) {
        let Some(state) = self.clip_editor.clone() else {
            return;
        };
        let Some(clip) = doc.arranger.clips.get(&clip_id).cloned() else {
            return;
        };
        let notwig_core::ClipPayload::Audio(audio) = &clip.payload else {
            return;
        };
        let Some(editor) = self
            .extension_audio_sub_editors
            .iter()
            .find(|editor| editor.id == editor_id)
            .cloned()
        else {
            return;
        };
        let painter = ctx
            .layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new(("audio-sub-editor-leaf", clip_id, editor_id)),
            ))
            .with_clip_rect(rect);
        let focused = ctx
            .input(|input| input.pointer.hover_pos())
            .is_some_and(|pos| rect.contains(pos));
        let snap = self.state.snap;
        let ppb = state
            .viewport
            .pixels_per_beat
            .clamp(Viewport::MIN_PPB, Viewport::MAX_PPB);
        let bar_length = doc.meta.bar_length();
        let beat_length = doc.meta.beat_length();
        let grid = snap.step(ppb, bar_length);
        let timeline_grid =
            TimelineGrid::new(state.viewport.start, ppb, bar_length, beat_length, snap);
        let slices = editor_slices(&clip, audio);
        self.extension_audio_sub_editor(
            ctx,
            &painter,
            &state,
            &clip,
            audio,
            doc,
            runtime,
            snap,
            grid,
            timeline_grid,
            rect,
            &editor,
            &slices,
            focused,
        );
    }
}

fn waveform_preview(
    audio: &AudioClipData,
    clip: &notwig_core::ClipEntity,
    runtime: &RuntimeView,
    map: &notwig_core::TempoMap,
    timeline: TimelineGrid,
    lanes: Rect,
) -> AudioWaveformPreview {
    let columns = usize::try_from(lanes.width().ceil().max(1.0) as u32).unwrap_or(1);
    let mut result = vec![AudioWaveformColumn::default(); columns];
    if audio.uses_slices() {
        for slice in &audio.slices {
            let asset_id = slice.asset_id.unwrap_or(audio.asset_id);
            let Some(waveform) = runtime.waveforms.get(&asset_id) else {
                continue;
            };
            let silent = map.samples_to_mus(slice.silent_prefix_samples);
            let gain = audio.gain_curve.as_ref().map(|curve| WaveformGain {
                curve,
                map: *map,
                local_start: slice.start + silent,
            });
            fill_waveform_columns(
                &mut result,
                waveform,
                timeline,
                lanes,
                clip.range.start + slice.start + silent,
                map.samples_to_mus(slice.audio_samples()),
                slice.source_start_sample,
                slice.source_end_sample,
                gain,
            );
        }
        return AudioWaveformPreview { columns: result };
    }
    let Some(waveform) = runtime.waveforms.get(&audio.asset_id) else {
        return AudioWaveformPreview { columns: result };
    };
    let gain = audio.gain_curve.as_ref().map(|curve| WaveformGain {
        curve,
        map: *map,
        local_start: TimeMus::zero(),
    });
    fill_waveform_columns(
        &mut result,
        waveform,
        timeline,
        lanes,
        clip.range.start,
        clip.range.length(),
        audio.source_start_sample,
        audio.source_end_sample,
        gain,
    );
    AudioWaveformPreview { columns: result }
}

#[allow(clippy::too_many_arguments)]
pub fn fill_waveform_columns(
    result: &mut [AudioWaveformColumn],
    waveform: &crate::shell::waveform::AudioWaveform,
    timeline: TimelineGrid,
    lanes: Rect,
    start: TimeMus,
    duration: TimeMus,
    source_start: u64,
    source_end: u64,
    gain: Option<WaveformGain<'_>>,
) {
    if duration <= TimeMus::zero() || source_end <= source_start {
        return;
    }
    let x1 = timeline.x_for_beat(start, lanes.left());
    let x2 = timeline.x_for_beat(start + duration, lanes.left());
    if x2 <= x1 {
        return;
    }
    let x1 = x1.max(lanes.left());
    let x2 = x2.min(lanes.right());
    if x2 <= x1 {
        return;
    }
    let left_column = ((x1 - lanes.left()).floor() as usize).min(result.len());
    let right_column = ((x2 - lanes.left()).ceil() as usize).min(result.len());
    if right_column <= left_column {
        return;
    }
    let fraction = |x: f32| ((x - lanes.left()) / lanes.width().max(1.0)).clamp(0.0, 1.0);
    let f1 = fraction(x1);
    let f2 = fraction(x2);
    let span = f2 - f1;
    if span <= 0.0 {
        return;
    }
    let sub_start = source_start as f64 + f64::from(f1) * (source_end - source_start) as f64;
    let sub_end = source_start as f64 + f64::from(f2) * (source_end - source_start) as f64;
    let peaks = waveform.column_peaks(
        sub_start.round().max(0.0) as u64,
        sub_end.round().max(0.0) as u64,
        right_column - left_column,
    );
    let peak_span = (sub_end - sub_start).max(f64::EPSILON);
    for (index, peak) in peaks.into_iter().enumerate() {
        let center = sub_start
            + (index as f64 + 0.5) / f64::from((right_column - left_column) as u32) * peak_span;
        let (min, max) = match &gain {
            Some(gain) => (
                peak.min * gain.gain_at_frame(source_start, center),
                peak.max * gain.gain_at_frame(source_start, center),
            ),
            None => (peak.min, peak.max),
        };
        let column = &mut result[left_column + index];
        if min.abs() > column.min.abs() {
            column.min = min;
        }
        if max.abs() > column.max.abs() {
            column.max = max;
        }
    }
}

fn paint_audio_sub_editor_placeholder(painter: &egui::Painter, target: Rect) {
    let target = target.intersect(painter.clip_rect());
    painter.with_clip_rect(target).text(
        target.center(),
        egui::Align2::CENTER_CENTER,
        "Extension sub-editor unavailable",
        egui::FontId::proportional(11.0),
        theme::TEXT_MUTED,
    );
}
