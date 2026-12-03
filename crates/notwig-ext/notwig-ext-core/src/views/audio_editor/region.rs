//! Builder-based audio-editor bottom panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

use crate::regions::AudioEditorBottomPanelRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

const PANEL_HEIGHT: f32 = 200.0;

/// Audio-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderAudioEditorRegion;

impl AudioEditorBottomPanelRegion for BuilderAudioEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let Some(editor) = state.ui.clip_editor.as_ref() else {
            return Task::ready(Ok(ui));
        };
        let Some(clip) = state.doc.arranger.clips.get(&editor.clip_id) else {
            return Task::ready(Ok(ui));
        };
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, PANEL_HEIGHT);
        let mut panel = ui.stack(Padding::ZERO);
        panel.rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            clip.name.clone().unwrap_or_else(|| "Audio Clip".into()),
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );
        let slices = match &clip.payload {
            notwig_core::ClipPayload::Audio(audio) => audio.slices.len(),
            notwig_core::ClipPayload::Midi(_) => 0,
        };
        column.label_with_style(
            format!(
                "{:?} · {:.2}–{:.2} beats · {slices} slice(s)",
                clip.kind,
                clip.range.start.as_f64(),
                clip.range.end.as_f64()
            ),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );
        column.label_with_style(
            format!("Editor surface: {:?}", editor.sub_editor),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );
        if let notwig_core::ClipPayload::Audio(audio) = &clip.payload {
            draw_waveform(&mut column, state, audio, clip.range, width - 20.0, &theme);
        }
        panel.add(column);
        ui.add(panel);
        Task::ready(Ok(ui))
    }
}

fn draw_waveform(
    column: &mut UiBuilder,
    state: &CoreUiState<'_>,
    audio: &notwig_core::sequencer::AudioClipData,
    range: notwig_core::RangeMus,
    width: f32,
    theme: &Theme,
) {
    let size = vec2(width.max(1.0), 90.0);
    let mut wave = column.stack(Padding::ZERO);
    wave.rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
    let origin = wave.min_rect().min;
    let duration_beats = (range.end.as_f64() - range.start.as_f64()).max(f64::EPSILON);

    if let Some(waveform) = state.runtime.waveforms.get(&audio.asset_id) {
        let frames = audio
            .source_end_sample
            .saturating_sub(audio.source_start_sample)
            .max(1);
        let half = size.y * 0.45;
        let center_y = size.y * 0.5;
        let columns = (size.x / 3.0).max(1.0) as u32;
        for index in 0..columns {
            let t0 = f64::from(index) / f64::from(columns);
            let t1 = f64::from(index + 1) / f64::from(columns);
            let start = audio.source_start_sample + (t0 * frames as f64) as u64;
            let end = audio.source_start_sample + (t1 * frames as f64) as u64;
            let (min, max) = crate::waveform::test_api::range_peak(waveform, start, end);
            let x = index as f32 * 3.0;
            let rect = Rect::from_min_size(Pos2::new(origin.x + x, origin.y), vec2(1.0, size.y));
            let mut line = wave.child_at(rect);
            let top = center_y - max.clamp(-1.0, 1.0) * half;
            let bottom = center_y - min.clamp(-1.0, 1.0) * half;
            line.line(
                vec![Pos2::new(0.0, top), Pos2::new(0.0, bottom)],
                theme.accent,
                1.0,
                vec2(1.0, size.y),
            );
            wave.overlay(line, rect);
        }
    }

    for slice in &audio.slices {
        let offset = (slice.start.as_f64() - range.start.as_f64()) / duration_beats;
        if !(0.0..=1.0).contains(&offset) {
            continue;
        }
        let x = size.x * offset as f32;
        let rect = Rect::from_min_size(Pos2::new(origin.x + x, origin.y), vec2(1.0, size.y));
        let mut line = wave.child_at(rect);
        line.rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(1.0, size.y)),
            theme.text_muted,
            0.0,
        );
        wave.overlay(line, rect);
    }

    column.add(wave);
}
