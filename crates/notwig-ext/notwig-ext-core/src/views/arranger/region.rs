//! Builder-based arranger region.

use egui::emath::{Pos2, Rect, vec2};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{UiColor, UiFont, UiTextStyle};

use crate::intent::UiIntent;
use crate::regions::ArrangerRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

const HEADER_WIDTH: f32 = 230.0;
const ROW_HEIGHT: f32 = 64.0;

/// Arranger region drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderArrangerRegion;

impl ArrangerRegion for BuilderArrangerRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let mut ui = ui;
        let size = ui.available_size();
        let origin = ui.min_rect().min;
        let area = Rect::from_min_size(origin, size);
        let mut canvas = ui.child_at(area);
        let theme = Theme::default();
        canvas.rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
        canvas.rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(HEADER_WIDTH, size.y)),
            theme.panel_light,
            0.0,
        );

        let lane_left = area.left() + HEADER_WIDTH;
        let lane_width = (size.x - HEADER_WIDTH).max(1.0);
        draw_grid(&mut canvas, state, lane_left, lane_width, size.y, &theme);

        let tracks: Vec<_> = state.doc.track_order.depth_first();
        for (index, track_id) in tracks.iter().enumerate() {
            let y = area.top() + index as f32 * ROW_HEIGHT;
            if y > area.bottom() {
                break;
            }
            let Some(track) = state.doc.tracks.get(track_id) else {
                continue;
            };
            let header_rect =
                Rect::from_min_size(Pos2::new(area.left(), y), vec2(HEADER_WIDTH, ROW_HEIGHT));
            let mut header = canvas.child_at(header_rect);
            header.rect_filled(
                Rect::from_min_size(Pos2::ZERO, header_rect.size()),
                if state.ui.state.selection.tracks.contains(track_id) {
                    theme.accent_dim
                } else {
                    theme.panel_light
                },
                0.0,
            );
            header.label_with_style(
                track.name.clone(),
                UiTextStyle {
                    font: UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            if canvas
                .overlay_with_response(header, header_rect, format!("arranger.track.{}", track.id))
                .pressed()
            {
                state.ui.emit(UiIntent::SelectTrack(track.id));
            }

            let lane_rect =
                Rect::from_min_size(Pos2::new(lane_left, y), vec2(lane_width, ROW_HEIGHT));
            let mut lane = canvas.child_at(lane_rect);
            lane.rect_filled(
                Rect::from_min_size(Pos2::ZERO, lane_rect.size()),
                if index % 2 == 0 {
                    theme.lane
                } else {
                    theme.panel
                },
                0.0,
            );
            canvas.overlay(lane, lane_rect);

            for clip in state.doc.arranger.clips.values() {
                if clip.track_id != *track_id {
                    continue;
                }
                let start_x = state
                    .ui
                    .state
                    .viewport
                    .beat_to_x(clip.range.start, lane_left);
                let end_x = state.ui.state.viewport.beat_to_x(clip.range.end, lane_left);
                let left = start_x.max(lane_left);
                let right = end_x.min(lane_left + lane_width);
                if right <= left {
                    continue;
                }
                let clip_rect = Rect::from_min_max(
                    Pos2::new(left, y + 4.0),
                    Pos2::new(right, y + ROW_HEIGHT - 4.0),
                );
                let mut clip_ui = canvas.child_at(clip_rect);
                let fill = clip.color.map_or_else(
                    || match clip.payload {
                        notwig_core::ClipPayload::Audio(_) => theme.clip_audio,
                        notwig_core::ClipPayload::Midi(_) => theme.clip_midi,
                    },
                    |color| UiColor::rgba(color.r, color.g, color.b, color.a),
                );
                clip_ui.rect_filled(Rect::from_min_size(Pos2::ZERO, clip_rect.size()), fill, 3.0);
                if state.ui.state.selection.clips.contains(&clip.id) {
                    clip_ui.rect_stroke(
                        Rect::from_min_size(Pos2::ZERO, clip_rect.size()),
                        theme.selection,
                        2.0,
                        3.0,
                    );
                }
                clip_ui.label_with_style(
                    clip.name.clone().unwrap_or_default(),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text,
                    },
                );
                if canvas
                    .overlay_with_response(clip_ui, clip_rect, format!("arranger.clip.{}", clip.id))
                    .pressed()
                {
                    state.ui.emit(UiIntent::SelectClip(clip.id));
                }
            }
        }

        if let Some(range) = state.doc.transport.loop_range
            && state.doc.transport.loop_enabled
        {
            let start = state
                .ui
                .state
                .viewport
                .beat_to_x(range.start, lane_left)
                .max(lane_left);
            let end = state
                .ui
                .state
                .viewport
                .beat_to_x(range.end, lane_left)
                .min(lane_left + lane_width);
            if end > start {
                let rect =
                    Rect::from_min_max(Pos2::new(start, area.top()), Pos2::new(end, area.bottom()));
                let mut loop_ui = canvas.child_at(rect);
                loop_ui.rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgba(255, 208, 122, 24),
                    0.0,
                );
                canvas.overlay(loop_ui, rect);
            }
        }

        let playhead_x = state
            .ui
            .state
            .viewport
            .beat_to_x(state.runtime.playhead, lane_left);
        if playhead_x >= lane_left && playhead_x <= lane_left + lane_width {
            let rect = Rect::from_min_max(
                Pos2::new(playhead_x - 1.0, area.top()),
                Pos2::new(playhead_x + 1.0, area.bottom()),
            );
            let mut line = canvas.child_at(rect);
            line.rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                theme.playhead,
                0.0,
            );
            canvas.overlay(line, rect);
        }

        ui.add(canvas);
        Task::ready(Ok(ui))
    }
}

fn draw_grid(
    canvas: &mut UiBuilder,
    state: &CoreUiState<'_>,
    lane_left: f32,
    lane_width: f32,
    height: f32,
    theme: &Theme,
) {
    let viewport = state.ui.state.viewport;
    let bar = state.doc.meta.bar_length().as_f64().max(f64::EPSILON);
    let start = viewport.start.as_f64();
    let visible = viewport.visible_beats(lane_width);
    let first = (start / bar).floor() as i64;
    let last = ((start + visible) / bar).ceil() as i64;
    for index in first..=last {
        let beat = index as f64 * bar;
        let x = lane_left + ((beat - start) as f32) * viewport.pixels_per_beat;
        if x < lane_left || x > lane_left + lane_width {
            continue;
        }
        let rect = Rect::from_min_max(Pos2::new(x, 0.0), Pos2::new(x + 1.0, height));
        let mut line = canvas.child_at(rect);
        line.rect_filled(
            Rect::from_min_size(Pos2::ZERO, rect.size()),
            theme.grid,
            0.0,
        );
        canvas.overlay(line, rect);
    }
}
