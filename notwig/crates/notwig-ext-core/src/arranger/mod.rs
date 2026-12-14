//! Arranger region extension definition.

use crate::shell::intent::UiIntent;
use crate::state::{AppUiState, MetersView, TransportView};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ProjectDoc;
use notwig_ui::Theme;
use notwig_ui::shell_widgets::icons::Icon;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiFontFamily, UiTextStyle};
use std::sync::{Arc, Mutex};
use teilbar_ui::UiBuilder;
const SCROLLBAR_HEIGHT: f32 = 14.0;
const ROW_HEIGHT: f32 = 64.0;
const RULER_HEIGHT: f32 = 38.0;
const AUTOMATION_ROW_HEIGHT: f32 = 40.0;

use crate::PACK;

use teilbar::prelude::*;

/// Draws the arranger through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Arranger {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the arranger.
#[teilbar_ext_point(PACK, Arranger, count = 1)]
pub struct ArrangerEp;

/// Core implementation: draws the arranger directly with
/// the document, runtime and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Default)]
pub struct CoreArranger {
    press_origin: Arc<Mutex<Option<Pos2>>>,
    resize: Arc<Mutex<Option<ClipResize>>>,
    last_click: Arc<Mutex<Option<(f64, Pos2)>>>,
    time_drag: Arc<Mutex<Option<(notwig_core::TrackId, notwig_core::TimeMus)>>>,
    menu: Arc<Mutex<Option<(notwig_core::ClipId, Pos2)>>>,
    track_menu: Arc<Mutex<Option<(notwig_core::TrackId, Pos2)>>>,
    add_menu: Arc<Mutex<Option<Pos2>>>,
    pan_drag: Arc<Mutex<Option<(notwig_core::TimeMus, Pos2)>>>,
    loop_drag: Arc<Mutex<Option<notwig_core::TimeMus>>>,
    loop_edit: Arc<Mutex<Option<LoopEdit>>>,
    header_resize: Arc<Mutex<Option<f32>>>,
    track_drag: Arc<Mutex<Option<TrackDrag>>>,
    scroll_y: Arc<Mutex<f32>>,
}

impl Arranger for CoreArranger {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::take::<crate::state::TransportView>(cx);
        let meters = crate::state::take::<crate::state::MetersView>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &transport, &meters, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        crate::state::store(cx, ui_state.editors);
        Ok(result)
    }
}

/// Registers the arranger point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ArrangerEp);
    pack.adds(ArrangerEp, CoreArranger::default);
}

pub(crate) mod edit;

impl CoreArranger {
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        meters: &MetersView,
        ui: UiBuilder,
    ) -> UiBuilder {
        let mut ui = ui;
        let size = ui.available_size();
        let command_modifier = ui.input().command || ui.input().ctrl;
        let shift_modifier = ui.input().shift;
        let additive_modifier = command_modifier || shift_modifier;
        let origin = ui.min_rect().min;
        let area = Rect::from_min_size(origin, size);
        let header_width = state.arranger_header_width.clamp(160.0, 520.0);
        let mut canvas = ui.child_at(area);
        let theme = Theme::default();
        canvas.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            UiColor::rgba(54, 54, 57, 255),
            0.0,
        );
        canvas.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(header_width, size.y)),
            UiColor::rgba(20, 20, 22, 255),
            0.0,
        );
        canvas.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(size.x, 2.0)),
            UiColor::rgb(60, 60, 60),
            0.0,
        );
        canvas.set_min_size(size);

        let lane_left = area.left() + header_width;
        let lane_width = (size.x - header_width).max(1.0);
        state.timeline_left = lane_left;
        state.arranger_rect = area;
        let body_top = area.top() + RULER_HEIGHT;
        let body_height = (size.y - RULER_HEIGHT - SCROLLBAR_HEIGHT).max(0.0);
        draw_grid(
            &mut canvas,
            state,
            doc,
            lane_left,
            lane_width,
            body_top,
            body_height,
            &theme,
        );

        let pointer = ui.input().pointer_pos;
        let pointer_inside_loop = pointer.is_some_and(|pointer| {
            doc.transport.loop_enabled
                && doc.transport.loop_range.is_some_and(|range| {
                    let x1 = state
                        .timeline
                        .viewport
                        .beat_to_x(range.start, lane_left)
                        .clamp(lane_left, lane_left + lane_width);
                    let x2 = state
                        .timeline
                        .viewport
                        .beat_to_x(range.end, lane_left)
                        .clamp(lane_left, lane_left + lane_width);
                    Rect::from_min_max(
                        Pos2::new(x1 - 6.0, area.top() + 10.0),
                        Pos2::new(x2.max(x1 + 1.0) + 6.0, area.top() + RULER_HEIGHT - 10.0),
                    )
                    .contains(pointer)
                })
        });
        if let Some(pointer) = pointer {
            let beat = state.timeline.viewport.x_to_beat(pointer.x, lane_left);
            if !pointer_inside_loop
                && pointer.y >= area.top()
                && pointer.y < body_top
                && pointer.x >= lane_left
                && ui.input().pointer_pressed
            {
                let bypass = ui.input().alt;
                let beat = snap_beat(state, doc, beat.max(notwig_core::TimeMus::zero()), bypass);
                let shift = ui.input().shift;
                if shift {
                    *self
                        .loop_drag
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(beat);
                } else {
                    state.emit(UiIntent::SetPlayStart(beat));
                }
            }
            if ui.input().pointer_released
                && let Some(start) = self
                    .loop_drag
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take()
            {
                let end = snap_beat(state, doc, beat, ui.input().alt)
                    .max(start + notwig_core::TimeMus::new(1, 16));
                if let Ok(range) = notwig_core::RangeMus::new(start.min(end), start.max(end)) {
                    state.emit(UiIntent::SetLoopRange(range));
                }
            }
        }

        let forest = doc.track_order.clone();
        let collapsed = &state.collapsed_tracks;
        let mut tracks = Vec::new();
        for root in &forest.roots {
            collect_visible_tracks(&forest, *root, 0, collapsed, &mut tracks);
        }
        let master_ids = tracks
            .iter()
            .filter(|(track_id, _)| {
                doc.tracks
                    .get(track_id)
                    .is_some_and(|track| track.kind == notwig_core::TrackKind::Master)
            })
            .map(|(track_id, _)| *track_id)
            .collect::<Vec<_>>();
        tracks.retain(|(track_id, _)| !master_ids.contains(track_id));
        tracks.extend(master_ids.iter().map(|track_id| (*track_id, 0usize)));
        let pinned_height = master_ids.len() as f32 * ROW_HEIGHT;
        let scroll_body_height = (body_height - pinned_height).max(0.0);
        let content_height = tracks
            .iter()
            .filter(|(track_id, _)| !master_ids.contains(track_id))
            .map(|(track_id, _)| {
                let automation_height = if state.automation_visible_tracks.contains(track_id) {
                    doc.automation.for_track(*track_id).len() as f32 * AUTOMATION_ROW_HEIGHT
                } else {
                    0.0
                };
                ROW_HEIGHT + automation_height
            })
            .sum::<f32>();
        let max_scroll = (content_height - scroll_body_height).max(0.0);
        let scroll_delta = ui.input().scroll_delta;
        if let Some(pos) = pointer
            && pos.x >= area.left()
            && pos.x <= area.right()
            && pos.y >= body_top
            && pos.y <= area.bottom()
        {
            if command_modifier && scroll_delta.y.abs() > f32::EPSILON {
                let old_ppb = state.timeline.viewport.pixels_per_beat;
                let next_ppb = (old_ppb * 2.0_f32.powf(scroll_delta.y / 240.0)).clamp(
                    crate::state::Viewport::MIN_PPB,
                    crate::state::Viewport::MAX_PPB,
                );
                let anchor = state.timeline.viewport.x_to_beat(pos.x, lane_left).as_f64();
                let anchor_offset = f64::from(pos.x - lane_left) / f64::from(next_ppb);
                state.timeline.viewport.start =
                    crate::shell::beats_to_time((anchor - anchor_offset).max(0.0));
                state.timeline.viewport.pixels_per_beat = next_ppb;
            } else if shift_modifier || scroll_delta.x.abs() > scroll_delta.y.abs() {
                let pan = if shift_modifier && scroll_delta.x.abs() > f32::EPSILON {
                    scroll_delta.x
                } else if shift_modifier {
                    scroll_delta.y
                } else {
                    scroll_delta.x
                };
                if pan.abs() > f32::EPSILON {
                    let ppb = state.timeline.viewport.pixels_per_beat.max(0.001);
                    state.timeline.viewport.start = crate::shell::beats_to_time(
                        (state.timeline.viewport.start.as_f64() - f64::from(pan) / f64::from(ppb))
                            .max(0.0),
                    );
                }
            } else if scroll_delta.y.abs() > f32::EPSILON {
                let mut scroll_y = self.scroll_y.lock().unwrap();
                *scroll_y = (*scroll_y - scroll_delta.y).clamp(0.0, max_scroll.max(0.0));
            }
        }
        {
            let mut scroll_y = self.scroll_y.lock().unwrap();
            *scroll_y = scroll_y.clamp(0.0, max_scroll.max(0.0));
        }
        let pinch = ui.input().zoom_delta;
        if (pinch - 1.0).abs() > 1e-4
            && scroll_delta.length_sq() <= f32::EPSILON
            && let Some(pos) = pointer
            && pos.x >= area.left()
            && pos.x <= area.right()
            && pos.y >= body_top
            && pos.y <= area.bottom()
        {
            let old_ppb = state.timeline.viewport.pixels_per_beat;
            let next_ppb = (old_ppb * pinch).clamp(
                crate::state::Viewport::MIN_PPB,
                crate::state::Viewport::MAX_PPB,
            );
            let anchor = state.timeline.viewport.x_to_beat(pos.x, lane_left).as_f64();
            let anchor_offset = f64::from(pos.x - lane_left) / f64::from(next_ppb);
            state.timeline.viewport.start =
                crate::shell::beats_to_time((anchor - anchor_offset).max(0.0));
            state.timeline.viewport.pixels_per_beat = next_ppb;
        }
        let scroll_y = *self.scroll_y.lock().unwrap();

        let middle_pressed =
            ui.input().pointer_button_pressed == Some(notwig_ui::PointerButton::Middle);
        let middle_down = ui
            .input()
            .pointer_buttons_down
            .contains(&notwig_ui::PointerButton::Middle);
        if middle_pressed
            && let Some(pos) = pointer
            && pos.x >= area.left()
            && pos.y >= body_top
            && pos.y <= area.bottom()
        {
            *self
                .pan_drag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) =
                Some((state.timeline.viewport.start, pos));
        }
        if let Some((start, origin)) = *self
            .pan_drag
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
        {
            if middle_down {
                if let Some(pos) = pointer {
                    let ppb = state.timeline.viewport.pixels_per_beat.max(0.001);
                    state.timeline.viewport.start = crate::shell::beats_to_time(
                        (start.as_f64() - f64::from(pos.x - origin.x) / f64::from(ppb)).max(0.0),
                    );
                }
            } else {
                *self
                    .pan_drag
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            }
        }

        let pointer_down = ui.input().pointer_down;
        let pointer_released = ui.input().pointer_released;
        let pointer_pressed = ui.input().pointer_pressed;
        let mut stored_press = self
            .press_origin
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if pointer_pressed && let Some(origin) = ui.input().pointer_press_origin {
            *stored_press = Some(origin);
        }
        let press_origin = stored_press.or_else(|| ui.input().pointer_press_origin);
        let mut resize = self
            .resize
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut header_bar = canvas.child_at(Rect::from_min_size(
            Pos2::new(area.left(), area.top()),
            vec2(header_width, RULER_HEIGHT),
        ));
        header_bar.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(header_width, RULER_HEIGHT)),
            theme.panel_light,
            0.0,
        );
        header_bar.label_with_style(
            "TRACKS",
            UiTextStyle {
                font: UiFont::proportional(14.0),
                color: theme.text,
            },
        );
        ui_scope!(header_bar.row(4.0, Padding::same(3.0)), {
            let add_response = header_bar.button_with_id("arranger.add.track", "+ Add track");
            if add_response.pressed() {
                *self
                    .add_menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Pos2::new(
                    area.left() + add_response.rect.left(),
                    area.top() + add_response.rect.bottom() + 2.0,
                ));
            }
        });
        canvas.overlay(
            header_bar,
            Rect::from_min_size(
                Pos2::new(area.left(), area.top()),
                vec2(header_width, RULER_HEIGHT),
            ),
        );

        let mut ruler = canvas.child_at(Rect::from_min_size(
            Pos2::new(lane_left, area.top()),
            vec2(lane_width, RULER_HEIGHT),
        ));
        ruler.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, vec2(lane_width, RULER_HEIGHT)),
            theme.panel_light,
            0.0,
        );
        let ruler_start = state.timeline.viewport.start.as_f64();
        let ruler_ppb = f64::from(state.timeline.viewport.pixels_per_beat.max(0.001));
        let bar = doc.meta.bar_length().as_f64().max(f64::EPSILON);
        let beat_length = doc.meta.beat_length().as_f64().max(f64::EPSILON);
        let first_beat = (ruler_start / beat_length).floor() as i64;
        let last_beat =
            ((ruler_start + f64::from(lane_width) / ruler_ppb) / beat_length).ceil() as i64;
        for index in first_beat..=last_beat {
            let beat = index as f64 * beat_length;
            if beat < 0.0 {
                continue;
            }
            let x = ((beat - ruler_start) as f32) * state.timeline.viewport.pixels_per_beat;
            if x < 0.0 || x > lane_width {
                continue;
            }
            let on_bar = (beat / bar).fract().abs() < 1e-6;
            let color = if on_bar {
                theme.grid_strong
            } else {
                theme.grid
            };
            let line_len = if on_bar { 8.0 } else { 5.0 };
            ruler.paint_line(
                vec![
                    Pos2::new(x, RULER_HEIGHT - line_len),
                    Pos2::new(x, RULER_HEIGHT),
                ],
                color,
                1.0,
                vec2(lane_width, RULER_HEIGHT),
            );
            let bar_index = (beat / bar).floor() as i64 + 1;
            let beat_in_bar =
                ((beat - (bar_index - 1) as f64 * bar) / beat_length).round() as i64 + 1;
            let label_rect = Rect::from_min_size(
                Pos2::new(lane_left + x + 3.0, area.top() + 3.0),
                vec2(44.0, 14.0),
            );
            let mut label = ruler.child_at(label_rect);
            label.label_with_style(
                format!("{bar_index}.{beat_in_bar}"),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color,
                },
            );
            ruler.overlay(label, label_rect);
        }
        canvas.overlay(
            ruler,
            Rect::from_min_size(Pos2::new(header_width, 0.0), vec2(lane_width, RULER_HEIGHT)),
        );
        if let Some(time) = &state.timeline.selection.time {
            let x1 = state
                .timeline
                .viewport
                .beat_to_x(time.range.start, lane_left)
                .clamp(lane_left, lane_left + lane_width);
            let x2 = state
                .timeline
                .viewport
                .beat_to_x(time.range.end, lane_left)
                .clamp(lane_left, lane_left + lane_width);
            if x2 > x1 {
                let rect = Rect::from_min_max(
                    Pos2::new(x1, area.top()),
                    Pos2::new(x2, area.top() + RULER_HEIGHT),
                );
                let mut fill = canvas.child_at(rect);
                fill.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgba(255, 210, 120, 34),
                    0.0,
                );
                canvas.overlay(fill, rect);
                for x in [x1, x2] {
                    let marker = Rect::from_min_max(
                        Pos2::new(x - 0.75, area.top()),
                        Pos2::new(x + 0.75, area.top() + RULER_HEIGHT),
                    );
                    let mut marker_line = canvas.child_at(marker);
                    marker_line.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, marker.size()),
                        UiColor::rgb(255, 255, 255),
                        0.0,
                    );
                    canvas.overlay(marker_line, marker);
                }
            }
        }
        if let Some(range) = doc.transport.loop_range
            && doc.transport.loop_enabled
        {
            let x1 = state
                .timeline
                .viewport
                .beat_to_x(range.start, lane_left)
                .clamp(lane_left, lane_left + lane_width);
            let x2 = state
                .timeline
                .viewport
                .beat_to_x(range.end, lane_left)
                .clamp(lane_left, lane_left + lane_width);
            if x2 > x1 {
                let rect = Rect::from_min_max(
                    Pos2::new(x1, area.top() + 14.0),
                    Pos2::new(x2.max(x1 + 1.0), area.top() + RULER_HEIGHT - 14.0),
                );
                let mut marker = canvas.child_at(rect);
                marker.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgb(66, 69, 77),
                    2.0,
                );
                marker.paint_rect_stroke(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgb(255, 255, 255),
                    1.0,
                    2.0,
                );
                canvas.overlay(marker, rect);
            }
        }
        let play_start_x = state
            .timeline
            .viewport
            .beat_to_x(transport.play_start, lane_left);
        if play_start_x >= lane_left && play_start_x <= lane_left + lane_width {
            let marker_rect =
                Rect::from_min_size(Pos2::new(play_start_x, area.top() + 2.0), vec2(10.0, 12.0));
            let mut marker = canvas.child_at(marker_rect);
            marker.paint_polygon(
                vec![
                    Pos2::new(0.0, 0.0),
                    Pos2::new(0.0, 10.0),
                    Pos2::new(9.0, 5.0),
                ],
                theme.accent,
                marker_rect.size(),
            );
            canvas.overlay(marker, marker_rect);
        }

        let group_anchor_start = if pointer_down && state.timeline.selection.clips.len() > 1 {
            press_origin.and_then(|origin| {
                state.timeline.selection.clips.iter().find_map(|id| {
                    let clip = doc.arranger.clips.get(id)?;
                    let row = state.track_rows.get(&clip.track_id)?;
                    let left = state
                        .timeline
                        .viewport
                        .beat_to_x(clip.range.start, lane_left)
                        .max(lane_left);
                    let right = state
                        .timeline
                        .viewport
                        .beat_to_x(clip.range.end, lane_left)
                        .min(lane_left + lane_width);
                    let rect = Rect::from_min_max(
                        Pos2::new(left, row.top() + 4.0),
                        Pos2::new(right, row.bottom() - 4.0),
                    );
                    rect.contains(origin).then_some(clip.range.start)
                })
            })
        } else {
            None
        };

        let mut row_y = body_top - scroll_y;
        for (index, (track_id, depth)) in tracks.iter().enumerate() {
            let is_master = master_ids.contains(track_id);
            let master_slot = master_ids.iter().position(|id| id == track_id).unwrap_or(0) as f32;
            let y = if is_master {
                body_top + body_height - pinned_height + master_slot * ROW_HEIGHT
            } else {
                row_y
            };
            if y > area.bottom() && !is_master {
                row_y = y + ROW_HEIGHT;
                continue;
            }
            let automation_height = if state.automation_visible_tracks.contains(track_id) {
                doc.automation.for_track(*track_id).len() as f32 * AUTOMATION_ROW_HEIGHT
            } else {
                0.0
            };
            let next_y = y + ROW_HEIGHT + automation_height;
            if !is_master && y < body_top {
                row_y = next_y;
                continue;
            }
            let Some(track) = doc.tracks.get(track_id).cloned() else {
                row_y = next_y;
                continue;
            };
            let header_rect =
                Rect::from_min_size(Pos2::new(area.left(), y), vec2(header_width, ROW_HEIGHT));
            let selected = state.timeline.selection.tracks.contains(track_id);
            let inactive = !track.active;
            let mut header = canvas.child_at(header_rect);
            header.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, header_rect.size()),
                if selected {
                    theme.panel_light
                } else {
                    UiColor::rgb(20, 20, 22)
                },
                0.0,
            );
            if selected {
                header.paint_rect_stroke(
                    Rect::from_min_size(Pos2::ZERO, header_rect.size()),
                    theme.accent,
                    1.0,
                    0.0,
                );
            }
            let strip_color = track.color.map_or_else(
                || match track.kind {
                    notwig_core::TrackKind::Audio => theme.clip_audio,
                    notwig_core::TrackKind::Instrument => theme.clip_midi,
                    notwig_core::TrackKind::Group => theme.accent_dim,
                    notwig_core::TrackKind::BusFx => theme.grid_strong,
                    notwig_core::TrackKind::Master => theme.selection,
                },
                |color| UiColor::rgba(color.r, color.g, color.b, color.a),
            );
            header.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, vec2(4.0, header_rect.height())),
                if inactive {
                    UiColor::rgba(strip_color.r, strip_color.g, strip_color.b, 110)
                } else {
                    strip_color
                },
                0.0,
            );
            let mut parent = forest.parent_of(*track_id);
            let mut level = 0;
            while let Some(parent_id) = parent {
                if let Some(parent_track) = doc.tracks.get(&parent_id) {
                    let strip = parent_track.color.map_or_else(
                        || match parent_track.kind {
                            notwig_core::TrackKind::Audio => theme.clip_audio,
                            notwig_core::TrackKind::Instrument => theme.clip_midi,
                            notwig_core::TrackKind::Group => theme.accent_dim,
                            notwig_core::TrackKind::BusFx => theme.grid_strong,
                            notwig_core::TrackKind::Master => theme.selection,
                        },
                        |color| UiColor::rgba(color.r, color.g, color.b, 170),
                    );
                    header.paint_rect_filled(
                        Rect::from_min_size(
                            Pos2::new(6.0 + level as f32 * 8.0, 0.0),
                            vec2(2.0, header_rect.height()),
                        ),
                        strip,
                        0.0,
                    );
                }
                parent = forest.parent_of(parent_id);
                level += 1;
            }
            let mut content = header.column(
                2.0,
                Padding {
                    left: 8.0 + *depth as f32 * 10.0,
                    right: 8.0,
                    top: 4.0,
                    bottom: 4.0,
                },
            );
            let mut header_row = content.row(4.0, Padding::ZERO);
            if forest.children_of(*track_id).is_empty() {
                header_row.spacer(vec2(12.0, 16.0));
            } else {
                let mut twisty = header_row.stack(Padding::ZERO);
                let twisty_size = vec2(12.0, 16.0);
                twisty.label_centered(
                    if state.collapsed_tracks.contains(track_id) {
                        "▸"
                    } else {
                        "▾"
                    },
                    UiTextStyle {
                        font: UiFont::proportional(10.0),
                        color: theme.text_muted,
                    },
                    twisty_size,
                );
                twisty.set_min_size(twisty_size);
                if header_row
                    .add_with_response(twisty, format!("arranger.track.{}.collapse", track.id))
                    .pressed()
                    && !state.collapsed_tracks.remove(track_id)
                {
                    state.collapsed_tracks.insert(*track_id);
                }
            }
            let icon = track_kind_icon(track.kind);
            header_row.label_with_style(
                icon.glyph().to_string(),
                UiTextStyle {
                    font: UiFont {
                        size: 14.0,
                        family: UiFontFamily::Name("Lucide".into()),
                    },
                    color: if inactive {
                        theme.text_muted
                    } else if selected {
                        theme.accent
                    } else {
                        theme.text
                    },
                },
            );
            let name_style = UiTextStyle {
                font: UiFont::proportional(13.0),
                color: if inactive {
                    theme.text_muted
                } else {
                    theme.text
                },
            };
            let name = clipped_name(&header_row, &track.name, &name_style, 52.0);
            header_row.label_with_style(name, name_style);
            header_row.spacer(vec2(50.0, 0.0));
            let arm = track_toggle(
                &mut header_row,
                format!("arranger.track.{}.arm", track.id),
                "R",
                track.record_armed,
                theme.playhead,
                &theme,
            );
            if arm.pressed() {
                state.emit(UiIntent::SetTrackRecordArm {
                    track_id: track.id,
                    armed: !track.record_armed,
                });
            }
            notwig_ui::widgets::tooltip(
                &mut header_row,
                &arm,
                if track.record_armed {
                    "Disarm track"
                } else {
                    "Record arm track"
                },
            );
            let solo = track_toggle(
                &mut header_row,
                format!("arranger.track.{}.solo", track.id),
                "S",
                track.mixer.solo,
                theme.accent,
                &theme,
            );
            if solo.pressed() {
                state.emit(UiIntent::SetTrackMixer {
                    track_id: track.id,
                    volume_db: None,
                    pan: None,
                    mute: None,
                    solo: Some(!track.mixer.solo),
                });
            }
            notwig_ui::widgets::tooltip(
                &mut header_row,
                &solo,
                if track.mixer.solo { "Unsolo" } else { "Solo" },
            );
            let mute = track_toggle(
                &mut header_row,
                format!("arranger.track.{}.mute", track.id),
                "M",
                track.mixer.mute,
                theme.playhead,
                &theme,
            );
            if mute.pressed() {
                state.emit(UiIntent::SetTrackMixer {
                    track_id: track.id,
                    volume_db: None,
                    pan: None,
                    mute: Some(!track.mixer.mute),
                    solo: None,
                });
            }
            notwig_ui::widgets::tooltip(
                &mut header_row,
                &mute,
                if track.mixer.mute { "Unmute" } else { "Mute" },
            );
            content.add(header_row);
            content.label_with_style(
                track.kind.name().to_owned(),
                UiTextStyle {
                    font: UiFont::proportional(10.0),
                    color: if inactive {
                        UiColor::rgba(
                            theme.text_muted.r,
                            theme.text_muted.g,
                            theme.text_muted.b,
                            150,
                        )
                    } else {
                        theme.text_muted
                    },
                },
            );
            let mut strip = content.row(4.0, Padding::ZERO);
            strip.spacer(vec2(24.0, 0.0));
            let volume = track.mixer.volume_db.0;
            if let Some(volume) = volume_fader(
                &mut strip,
                format!("arranger.track.{}.volume", track.id),
                volume,
                -60.0,
                6.0,
                &theme,
            ) {
                state.emit(UiIntent::SetTrackMixer {
                    track_id: track.id,
                    volume_db: Some(notwig_core::Db(volume)),
                    pan: None,
                    mute: None,
                    solo: None,
                });
            }
            let meter_size = vec2(12.0, 12.0);
            let mut menu = strip.stack(Padding::ZERO);
            let menu_size = vec2(18.0, 12.0);
            menu.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, menu_size), theme.grid, 3.0);
            menu.label_centered(
                crate::shell::Icon::Menu.glyph().to_string(),
                UiTextStyle {
                    font: UiFont {
                        size: 10.0,
                        family: UiFontFamily::Name("Lucide".into()),
                    },
                    color: theme.text_muted,
                },
                menu_size,
            );
            menu.set_min_size(menu_size);
            let menu_response =
                strip.add_with_response(menu, format!("arranger.track.{}.automation", track.id));
            if menu_response.pressed() && !state.automation_visible_tracks.remove(track_id) {
                state.automation_visible_tracks.insert(*track_id);
            }
            notwig_ui::widgets::tooltip(&mut strip, &menu_response, "Show active automation lanes");
            ui_scope!(strip.stack(Padding::ZERO), {
                strip.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, meter_size),
                    theme.extreme_bg,
                    2.0,
                );
                let levels = meters.meters.get(track_id).copied().unwrap_or_default();
                for (channel, peak) in [levels.peak_l, levels.peak_r].into_iter().enumerate() {
                    let ratio = peak.clamp(0.0, 1.0);
                    let height = ratio * (meter_size.y - 2.0);
                    strip.paint_rect_filled(
                        Rect::from_min_max(
                            Pos2::new(2.0 + channel as f32 * 4.0, meter_size.y - 1.0 - height),
                            Pos2::new(4.0 + channel as f32 * 4.0, meter_size.y - 1.0),
                        ),
                        if peak >= 1.0 {
                            theme.playhead
                        } else {
                            theme.accent
                        },
                        1.0,
                    );
                }
                strip.set_min_size(meter_size);
            });
            content.add(strip);
            header.add(content);
            let header_response = canvas.overlay_with_response(
                header,
                header_rect,
                format!("arranger.track.{}", track.id),
            );
            if header_response.pressed() {
                if shift_modifier {
                    let ids = tracks.iter().map(|(id, _)| *id).collect::<Vec<_>>();
                    if let Some(primary) = state.timeline.selection.primary_track()
                        && let (Some(from), Some(to)) = (
                            ids.iter().position(|id| *id == primary),
                            ids.iter().position(|id| *id == track.id),
                        )
                    {
                        let (start, end) = if from <= to { (from, to) } else { (to, from) };
                        state.timeline.selection.select_track(ids[start], false);
                        for id in &ids[start..=end] {
                            if *id != ids[start] {
                                state.timeline.selection.select_track(*id, true);
                            }
                        }
                    } else {
                        state.timeline.selection.select_track(track.id, false);
                    }
                } else {
                    state
                        .timeline
                        .selection
                        .select_track(track.id, command_modifier);
                }
                state.emit(UiIntent::SelectTrack(track.id));
            }
            let header_double_clicked = pointer.is_some_and(|pos| header_rect.contains(pos))
                && ui.input().pointer_button_double_clicked
                    == Some(notwig_ui::PointerButton::Primary);
            if header_double_clicked {
                state.shell.currently_opened = Some(crate::state::OpenedEditor::DeviceEditor);
            }
            if pointer_pressed
                && let Some(pos) = pointer
                && header_rect.contains(pos)
                && track.kind != notwig_core::TrackKind::Master
            {
                *self
                    .track_drag
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(TrackDrag {
                    track_id: track.id,
                    start: pos,
                    target: index,
                });
            }
            let secondary =
                ui.input().pointer_button_pressed == Some(notwig_ui::PointerButton::Secondary);
            if secondary
                && let Some(pos) = pointer
                && header_rect.contains(pos)
            {
                *self
                    .track_menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((track.id, pos));
            }

            state.track_rows.insert(
                *track_id,
                Rect::from_min_size(Pos2::new(area.left(), y), vec2(area.width(), ROW_HEIGHT)),
            );
            let lane_rect =
                Rect::from_min_size(Pos2::new(lane_left, y), vec2(lane_width, ROW_HEIGHT));
            let mut lane = canvas.child_at(lane_rect);
            lane.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, lane_rect.size()),
                UiColor::rgba(54, 54, 57, 255),
                0.0,
            );
            canvas.overlay(lane, lane_rect);
            // Draw the beat grid over the lane fill but below clips.
            draw_grid(
                &mut canvas,
                state,
                doc,
                lane_left,
                lane_width,
                y,
                ROW_HEIGHT,
                &theme,
            );

            let clips: Vec<_> = doc.arranger.clips.values().cloned().collect();
            for clip in clips {
                if clip.track_id != *track_id {
                    continue;
                }
                let start_x = state
                    .timeline
                    .viewport
                    .beat_to_x(clip.range.start, lane_left);
                let end_x = state.timeline.viewport.beat_to_x(clip.range.end, lane_left);
                let left = start_x.max(lane_left);
                let right = end_x.min(lane_left + lane_width);
                if right <= left {
                    continue;
                }
                let base_rect = Rect::from_min_max(
                    Pos2::new(left, y + 4.0),
                    Pos2::new(right, y + ROW_HEIGHT - 4.0),
                );
                let pressed_here = press_origin.is_some_and(|origin| base_rect.contains(origin));
                let drag_delta = if pressed_here {
                    pointer.map_or(egui::Vec2::ZERO, |pos| pos - press_origin.unwrap_or(pos))
                } else {
                    egui::Vec2::ZERO
                };
                let group_preview = group_anchor_start.is_some()
                    && state.timeline.selection.clips.contains(&clip.id);
                let anchor_start = group_anchor_start.unwrap_or(clip.range.start);
                let preview_delta = if pointer_down && (pressed_here || group_preview) {
                    let bypass = ui.input().shift || ui.input().alt;
                    if bypass {
                        vec2(drag_delta.x, if group_preview { 0.0 } else { drag_delta.y })
                    } else {
                        let delta_beats = f64::from(drag_delta.x)
                            / f64::from(state.timeline.viewport.pixels_per_beat.max(0.001));
                        let target = crate::shell::beats_to_time(
                            (anchor_start.as_f64() + delta_beats).max(0.0),
                        );
                        let snapped = snap_beat(state, doc, target, false);
                        let snapped_delta = (snapped.as_f64() - anchor_start.as_f64()) as f32;
                        vec2(
                            snapped_delta * state.timeline.viewport.pixels_per_beat,
                            if group_preview { 0.0 } else { drag_delta.y },
                        )
                    }
                } else {
                    egui::Vec2::ZERO
                };
                let clip_rect = if pointer_down && (pressed_here || group_preview) {
                    base_rect.translate(preview_delta)
                } else {
                    base_rect
                };
                let mut clip_ui = canvas.child_at(clip_rect);
                let fill = clip.color.map_or_else(
                    || match clip.payload {
                        notwig_core::ClipPayload::Audio(_) => theme.clip_audio,
                        notwig_core::ClipPayload::Midi(_) => theme.clip_midi,
                    },
                    |color| UiColor::rgba(color.r, color.g, color.b, color.a),
                );
                clip_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, clip_rect.size()),
                    fill,
                    3.0,
                );
                if state.timeline.selection.clips.contains(&clip.id) {
                    clip_ui.paint_rect_stroke(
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
                for (edge, handle) in [
                    (
                        ResizeEdge::Start,
                        Rect::from_min_max(
                            Pos2::new(base_rect.left(), base_rect.top()),
                            Pos2::new(base_rect.left() + 6.0, base_rect.bottom()),
                        ),
                    ),
                    (
                        ResizeEdge::End,
                        Rect::from_min_max(
                            Pos2::new(base_rect.right() - 6.0, base_rect.top()),
                            Pos2::new(base_rect.right(), base_rect.bottom()),
                        ),
                    ),
                ] {
                    let mut handle_ui = canvas.child_at(handle);
                    handle_ui.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, handle.size()),
                        theme.selection,
                        2.0,
                    );
                    canvas.overlay(handle_ui, handle);
                    if pointer_pressed && pointer.is_some_and(|pos| handle.contains(pos)) {
                        *resize = Some(ClipResize {
                            clip_id: clip.id,
                            start: clip.range.start,
                            end: clip.range.end,
                            edge,
                        });
                    }
                }
                let response = canvas.overlay_with_response(
                    clip_ui,
                    clip_rect,
                    format!("arranger.clip.{}", clip.id),
                );
                if response.pressed() {
                    state
                        .timeline
                        .selection
                        .select_clip(clip.id, clip.track_id, additive_modifier);
                    state.emit(UiIntent::SelectClip(clip.id));
                }
                let clip_double_clicked = pointer.is_some_and(|pos| clip_rect.contains(pos))
                    && ui.input().pointer_button_double_clicked
                        == Some(notwig_ui::PointerButton::Primary);
                if clip_double_clicked {
                    state.open_editor_for_clip(doc, clip.id);
                }
                let secondary =
                    ui.input().pointer_button_pressed == Some(notwig_ui::PointerButton::Secondary);
                if secondary
                    && let Some(pos) = pointer
                    && base_rect.contains(pos)
                {
                    *self
                        .menu
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((clip.id, pos));
                }
                if pointer_released && pressed_here && resize.is_none() {
                    let mut delta_beats = f64::from(drag_delta.x)
                        / f64::from(state.timeline.viewport.pixels_per_beat.max(0.001));
                    let bypass = ui.input().shift || ui.input().alt;
                    if !bypass {
                        let target = crate::shell::beats_to_time(
                            (clip.range.start.as_f64() + delta_beats).max(0.0),
                        );
                        let snapped = snap_beat(state, doc, target, false);
                        delta_beats = snapped.as_f64() - clip.range.start.as_f64();
                    }
                    let target_track = pointer
                        .and_then(|pos| {
                            state
                                .track_rows
                                .iter()
                                .find(|(_, rect)| rect.contains(pos))
                                .map(|(id, _)| *id)
                        })
                        .unwrap_or(*track_id);
                    if delta_beats.abs() > 1e-9 || target_track != *track_id {
                        let selected: Vec<_> =
                            state.timeline.selection.clips.iter().copied().collect();
                        if selected.len() > 1 && selected.contains(&clip.id) {
                            let mut moves = Vec::with_capacity(selected.len());
                            for id in selected {
                                let Some(entity) = doc.arranger.clips.get(&id) else {
                                    continue;
                                };
                                let start = crate::shell::beats_to_time(
                                    (entity.range.start.as_f64() + delta_beats).max(0.0),
                                );
                                let end = crate::shell::beats_to_time(
                                    (entity.range.end.as_f64() + delta_beats).max(start.as_f64()),
                                );
                                if let Ok(range) = notwig_core::RangeMus::new(start, end) {
                                    moves.push((id, entity.track_id, range));
                                }
                            }
                            state.emit(UiIntent::MoveClips { clips: moves });
                        } else {
                            let start = crate::shell::beats_to_time(
                                (clip.range.start.as_f64() + delta_beats).max(0.0),
                            );
                            let end = crate::shell::beats_to_time(
                                (clip.range.end.as_f64() + delta_beats).max(start.as_f64()),
                            );
                            if let Ok(range) = notwig_core::RangeMus::new(start, end) {
                                state.emit(UiIntent::MoveClip {
                                    clip_id: clip.id,
                                    track_id: target_track,
                                    range,
                                });
                            }
                        }
                    }
                }
            }

            let mut time_drag = self
                .time_drag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if pointer_pressed
                && let Some(pos) = pointer
                && lane_rect.contains(pos)
            {
                let bypass = ui.input().shift || ui.input().alt;
                let beat = snap_beat(
                    state,
                    doc,
                    state.timeline.viewport.x_to_beat(pos.x, lane_left),
                    bypass,
                );
                let clip_here = doc
                    .arranger
                    .clips
                    .values()
                    .filter(|clip| clip.track_id == *track_id)
                    .any(|clip| clip.range.contains(beat));
                if !clip_here {
                    *time_drag = Some((*track_id, beat));
                }
            }
            if let Some((_, start)) = *time_drag
                && pointer_down
                && let Some(pos) = pointer
                && lane_rect.contains(pos)
            {
                let bypass = ui.input().shift || ui.input().alt;
                let current = snap_beat(
                    state,
                    doc,
                    state.timeline.viewport.x_to_beat(pos.x, lane_left),
                    bypass,
                );
                let from = state
                    .timeline
                    .viewport
                    .beat_to_x(start.min(current), lane_left)
                    .max(lane_left);
                let to = state
                    .timeline
                    .viewport
                    .beat_to_x(start.max(current), lane_left)
                    .min(lane_left + lane_width);
                if to > from {
                    let rect = Rect::from_min_max(
                        Pos2::new(from, y + 1.0),
                        Pos2::new(to, y + ROW_HEIGHT - 1.0),
                    );
                    let mut selection = canvas.child_at(rect);
                    selection.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, rect.size()),
                        UiColor::rgba(255, 210, 120, 34),
                        0.0,
                    );
                    canvas.overlay(selection, rect);
                    for x in [from, to] {
                        let marker = Rect::from_min_max(
                            Pos2::new(x - 0.75, area.top()),
                            Pos2::new(x + 0.75, body_top),
                        );
                        let mut marker_line = canvas.child_at(marker);
                        marker_line.paint_rect_filled(
                            Rect::from_min_size(Pos2::ZERO, marker.size()),
                            UiColor::rgb(255, 255, 255),
                            0.0,
                        );
                        canvas.overlay(marker_line, marker);
                    }
                }
            }
            if pointer_released && let Some((id, start)) = time_drag.take() {
                let bypass = ui.input().shift || ui.input().alt;
                let current = snap_beat(
                    state,
                    doc,
                    pointer.map_or(start, |pos| {
                        state.timeline.viewport.x_to_beat(pos.x, lane_left)
                    }),
                    bypass,
                );
                if let Ok(range) =
                    notwig_core::RangeMus::new(start.min(current), start.max(current))
                {
                    state.timeline.selection.select_time(range, &[id]);
                }
            }
            if time_drag.is_none()
                && let Some(time) = &state.timeline.selection.time
                && time.contains_track(*track_id)
            {
                let from = state
                    .timeline
                    .viewport
                    .beat_to_x(time.range.start, lane_left)
                    .clamp(lane_left, lane_left + lane_width);
                let to = state
                    .timeline
                    .viewport
                    .beat_to_x(time.range.end, lane_left)
                    .clamp(lane_left, lane_left + lane_width);
                if to > from {
                    let rect = Rect::from_min_max(
                        Pos2::new(from, y + 1.0),
                        Pos2::new(to, y + ROW_HEIGHT - 1.0),
                    );
                    let mut selection = canvas.child_at(rect);
                    selection.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, rect.size()),
                        UiColor::rgba(255, 210, 120, 34),
                        0.0,
                    );
                    for x in [from, to] {
                        selection.paint_rect_filled(
                            Rect::from_min_size(
                                Pos2::new(x - from - 0.75, 0.0),
                                vec2(1.5, rect.height()),
                            ),
                            UiColor::rgb(255, 255, 255),
                            0.0,
                        );
                    }
                    canvas.overlay(selection, rect);
                }
            }

            let now = ui.input().time;
            let mut last_click = self
                .last_click
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let double_clicked = if pointer_pressed
                && let Some(pos) = pointer
                && lane_rect.contains(pos)
            {
                let double_clicked = last_click
                    .is_some_and(|(time, last)| now - time < 0.35 && last.distance(pos) < 5.0);
                *last_click = Some((now, pos));
                double_clicked
            } else {
                false
            };
            if double_clicked && let Some(pos) = pointer {
                let grid = state.timeline.snap.step(
                    state.timeline.viewport.pixels_per_beat,
                    doc.meta.bar_length(),
                );
                let shift = ui.input().shift || ui.input().alt;
                let beat = notwig_ext_core::snap_time(
                    state.timeline.viewport.x_to_beat(pos.x, lane_left),
                    grid,
                    shift,
                );
                let blocked = doc
                    .arranger
                    .clips
                    .values()
                    .filter(|clip| clip.track_id == *track_id)
                    .any(|clip| clip.range.contains(beat));
                if !blocked {
                    let mut end = beat + notwig_core::TimeMus::new(4, 1);
                    for clip in doc
                        .arranger
                        .clips
                        .values()
                        .filter(|clip| clip.track_id == *track_id)
                    {
                        if clip.range.start > beat && clip.range.start < end {
                            end = clip.range.start;
                        }
                    }
                    if end > beat
                        && let Ok(range) = notwig_core::RangeMus::new(beat, end)
                    {
                        match track.kind {
                            notwig_core::TrackKind::Instrument => {
                                state.emit(UiIntent::CreateMidiClip {
                                    track_id: *track_id,
                                    range,
                                });
                            }
                            notwig_core::TrackKind::Audio => {
                                state.emit(UiIntent::CreateAudioClip {
                                    track_id: *track_id,
                                    range,
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }

            let mut lane_y = y + ROW_HEIGHT;
            if state.automation_visible_tracks.contains(track_id) {
                let lanes: Vec<_> = doc
                    .automation
                    .for_track(*track_id)
                    .into_iter()
                    .cloned()
                    .collect();
                for lane in lanes {
                    let row_rect = Rect::from_min_size(
                        Pos2::new(area.left(), lane_y),
                        vec2(area.width(), AUTOMATION_ROW_HEIGHT),
                    );
                    let mut row = canvas.child_at(row_rect);
                    row.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, row_rect.size()),
                        theme.panel,
                        0.0,
                    );
                    row.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, vec2(header_width, AUTOMATION_ROW_HEIGHT)),
                        theme.panel_light,
                        0.0,
                    );
                    let marker = if lane.bipolar { "±" } else { "0..1" };
                    let label = match lane.target {
                        notwig_core::AutomationTarget::Track { param, .. } => {
                            format!("{} automation · {marker}", param.label())
                        }
                        notwig_core::AutomationTarget::Device { device_id, .. } => {
                            let name = doc
                                .devices
                                .get(&device_id)
                                .and_then(|device| device.name.clone())
                                .unwrap_or_else(|| "Device".into());
                            format!("{name} automation · {marker}")
                        }
                    };
                    row.label_left_centered(
                        label,
                        UiTextStyle {
                            font: UiFont::proportional(11.0),
                            color: theme.text_muted,
                        },
                        vec2(header_width - 12.0, AUTOMATION_ROW_HEIGHT),
                    );
                    let value_span = (lane.value_max - lane.value_min).max(f64::EPSILON);
                    let curve_height = AUTOMATION_ROW_HEIGHT - 8.0;
                    let points = lane
                        .curve
                        .points()
                        .iter()
                        .map(|point| {
                            let x = state.timeline.viewport.beat_to_x(point.time, lane_left)
                                - area.left();
                            let y = 4.0
                                + (1.0 - (point.value - lane.value_min) / value_span) as f32
                                    * curve_height;
                            Pos2::new(x, y)
                        })
                        .collect::<Vec<_>>();
                    if points.len() > 1 {
                        row.paint_line(points.clone(), theme.accent, 1.5, row_rect.size());
                    }
                    for point in &points {
                        row.paint_circle(
                            *point,
                            3.0,
                            Some(theme.selection),
                            Some((theme.panel, 1.0)),
                            row_rect.size(),
                        );
                    }
                    let double_clicked = ui.input().pointer_button_double_clicked
                        == Some(notwig_ui::PointerButton::Primary);
                    let response = canvas.overlay_with_response(
                        row,
                        row_rect,
                        format!("arranger.automation.{}", lane.id),
                    );
                    if double_clicked && pointer.is_some_and(|pos| row_rect.contains(pos)) {
                        state.open_automation_editor(lane.id, lane.curve.clone());
                    }
                    let _ = response;
                    lane_y += AUTOMATION_ROW_HEIGHT;
                }
            }
            row_y = lane_y;
        }

        let handle_rect = Rect::from_min_size(
            Pos2::new(area.left() + header_width - 3.0, area.top() + RULER_HEIGHT),
            vec2(6.0, body_height),
        );
        canvas.paint_rect_at(
            Pos2::ZERO,
            Rect::from_min_size(
                Pos2::new(handle_rect.center().x, handle_rect.top()),
                vec2(1.0, handle_rect.height()),
            ),
            Some(theme.grid),
            None,
            0.0,
        );
        let mut resizing = self
            .header_resize
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if pointer_pressed
            && let Some(pos) = pointer
            && handle_rect.contains(pos)
        {
            *resizing = Some(pos.x);
        }
        if let Some(last) = *resizing
            && let Some(pos) = pointer
        {
            let delta = pos.x - last;
            if delta != 0.0 {
                state.arranger_header_width =
                    (state.arranger_header_width + delta).clamp(160.0, 520.0);
            }
            *resizing = Some(pos.x);
        }
        if pointer.is_some_and(|pos| handle_rect.contains(pos)) {
            canvas.set_cursor_icon(teilbar_ui::UiCursor::ResizeHorizontal);
        }
        if pointer_released {
            *resizing = None;
        }
        drop(resizing);

        let controls_width = 62.0;
        let scroll_rect = Rect::from_min_max(
            Pos2::new(area.left(), area.bottom() - SCROLLBAR_HEIGHT),
            Pos2::new(area.right() - controls_width, area.bottom() + 2.0),
        );
        let track_rect = Rect::from_min_max(
            Pos2::new(
                scroll_rect.left() + header_width + 4.0,
                scroll_rect.top() + 4.0,
            ),
            Pos2::new(scroll_rect.right() - 4.0, scroll_rect.bottom()),
        );
        let ppb = state.timeline.viewport.pixels_per_beat.max(0.001);
        let visible_beats = f64::from(track_rect.width().max(1.0)) / f64::from(ppb);
        let content_end = doc
            .arranger
            .clips
            .values()
            .map(|clip| clip.range.end.as_f64())
            .fold(8.0_f64, f64::max)
            + 4.0;
        let total = content_end.max(visible_beats);
        let thumb_width = (visible_beats / total * f64::from(track_rect.width()))
            .clamp(24.0, f64::from(track_rect.width()).max(24.0));
        let thumb_x = ((state.timeline.viewport.start.as_f64() / total)
            * f64::from(track_rect.width()))
        .clamp(0.0, (f64::from(track_rect.width()) - thumb_width).max(0.0));
        canvas.paint_rect_at(
            Pos2::ZERO,
            scroll_rect,
            Some(UiColor::rgba(38, 38, 41, 255)),
            None,
            0.0,
        );
        canvas.paint_rect_at(
            Pos2::ZERO,
            track_rect,
            Some(UiColor::rgba(38, 38, 41, 255)),
            None,
            3.0,
        );
        canvas.paint_rect_at(
            Pos2::ZERO,
            Rect::from_min_max(
                Pos2::new(track_rect.left() + thumb_x as f32, track_rect.top() + 4.0),
                Pos2::new(
                    track_rect.left() + thumb_x as f32 + thumb_width as f32,
                    track_rect.bottom() - 1.0,
                ),
            ),
            Some(UiColor::rgba(150, 150, 158, 255)),
            None,
            3.0,
        );
        if (pointer_pressed || pointer_down)
            && let Some(pos) = pointer
            && let Some(origin) = ui.input().pointer_press_origin
        {
            let local = pos - origin;
            let _ = local;
            let ratio = f64::from(
                ((pos.x - track_rect.left()) / track_rect.width().max(1.0)).clamp(0.0, 1.0),
            );
            let start =
                (ratio * total - visible_beats * 0.5).clamp(0.0, (total - visible_beats).max(0.0));
            state.timeline.viewport.start = crate::shell::beats_to_time(start);
        }

        // Snap and grid controls occupy the reserved strip at the end of the
        // scrollbar row, matching the original timeline controls.
        let snap_height = 16.0_f32.min(scroll_rect.height()).max(14.0);
        let snap_top = scroll_rect.center().y - snap_height * 0.5;
        let snap_rect = Rect::from_min_size(
            Pos2::new(area.right() - 62.0, snap_top),
            vec2(20.0, snap_height),
        );
        let grid_rect = Rect::from_min_size(
            Pos2::new(snap_rect.right() + 4.0, snap_top),
            vec2(38.0, snap_height),
        );
        let snap_text = if state.timeline.snap.enabled {
            "S"
        } else {
            "-"
        };
        let snap_response = canvas.add_with_response(
            {
                let mut snap = canvas.child_at(snap_rect);
                snap.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, snap_rect.size()),
                    if state.timeline.snap.enabled {
                        theme.accent_dim
                    } else {
                        theme.panel_light
                    },
                    3.0,
                );
                snap.label_centered(
                    snap_text,
                    UiTextStyle {
                        font: UiFont::proportional(10.0),
                        color: theme.text,
                    },
                    snap_rect.size(),
                );
                snap
            },
            "arranger.snap",
        );
        if snap_response.pressed() {
            state.timeline.snap.enabled = !state.timeline.snap.enabled;
        }
        let levels = notwig_ext_core::SNAP_LEVELS;
        let level_labels: Vec<String> = levels.iter().map(|level| level.label()).collect();
        let level_refs: Vec<&str> = level_labels.iter().map(String::as_str).collect();
        let level_initial = levels
            .iter()
            .position(|level| *level == state.timeline.snap.level)
            .unwrap_or(0);
        let (mut level_index, mut level_open) = state
            .shell
            .combo_states
            .get("arranger.snap.level")
            .copied()
            .unwrap_or((level_initial, false));
        let mut grid = canvas.child_at(grid_rect);
        let _ = teilbar_ui::widgets::combo_box_sized(
            &mut grid,
            "arranger.snap.level",
            &mut level_index,
            &mut level_open,
            &level_refs,
            grid_rect.width(),
        );
        canvas.overlay(grid, grid_rect);
        if level_index != level_initial {
            state.timeline.snap.level = levels[level_index.min(levels.len() - 1)];
        }
        state
            .shell
            .combo_states
            .insert("arranger.snap.level".to_owned(), (level_index, level_open));

        let pending_drag = {
            self.track_drag
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take()
        };
        if let Some(mut drag) = pending_drag {
            let mut rows = state
                .track_rows
                .iter()
                .map(|(id, rect)| (*id, *rect))
                .collect::<Vec<_>>();
            rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
            if let Some(pos) = pointer {
                drag.target = rows
                    .iter()
                    .filter(|(_, rect)| pos.y > rect.center().y)
                    .count();
                let moved = pos.distance(drag.start) > 4.0;
                let line_y = rows
                    .get(drag.target)
                    .map_or_else(
                        || rows.last().map(|(_, rect)| rect.bottom()),
                        |(_, rect)| Some(rect.top()),
                    )
                    .unwrap_or(pos.y);
                canvas.paint_rect_at(
                    Pos2::ZERO,
                    Rect::from_min_size(
                        Pos2::new(area.left(), line_y - 1.0),
                        vec2(area.width(), 2.0),
                    ),
                    Some(theme.accent),
                    None,
                    1.0,
                );
                if pointer_released {
                    let origin = rows
                        .iter()
                        .position(|(id, _)| *id == drag.track_id)
                        .unwrap_or(drag.target);
                    if moved && drag.target != origin {
                        let index = if drag.target > origin {
                            drag.target - 1
                        } else {
                            drag.target
                        };
                        state.emit(UiIntent::MoveTrack {
                            id: drag.track_id,
                            parent: None,
                            index,
                        });
                    }
                } else {
                    *self
                        .track_drag
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(drag);
                }
            } else {
                *self
                    .track_drag
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(drag);
            }
        }

        if let Some(preview) = state.drag_preview.clone() {
            let ghost_row = match preview.target {
                crate::shell::intent::DropAudioTarget::Track(track_id) => state
                    .track_rows
                    .get(&track_id)
                    .map(|row| (row.top(), ROW_HEIGHT)),
                crate::shell::intent::DropAudioTarget::NewTrack { index } => {
                    let order = doc.track_order.depth_first();
                    let line_y = order
                        .get(index)
                        .and_then(|id| state.track_rows.get(id))
                        .map(Rect::top)
                        .or_else(|| state.track_rows.values().map(Rect::bottom).reduce(f32::max))
                        .unwrap_or(body_top);
                    let line = Rect::from_min_size(
                        Pos2::new(area.left(), line_y - 1.0),
                        vec2(area.width(), 2.0),
                    );
                    let mut line_ui = canvas.child_at(line);
                    line_ui.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, line.size()),
                        theme.accent,
                        1.0,
                    );
                    canvas.overlay(line_ui, line);
                    Some((line_y + 4.0, ROW_HEIGHT - 8.0))
                }
                crate::shell::intent::DropAudioTarget::ClipEditor { .. } => None,
            };
            if let Some((top, height)) = ghost_row {
                let start = state
                    .timeline
                    .viewport
                    .beat_to_x(preview.at, lane_left)
                    .max(lane_left);
                let end = state
                    .timeline
                    .viewport
                    .beat_to_x(preview.at + preview.duration, lane_left)
                    .min(lane_left + lane_width);
                if end > start {
                    let rect =
                        Rect::from_min_max(Pos2::new(start, top), Pos2::new(end, top + height));
                    let mut ghost = canvas.child_at(rect);
                    ghost.paint_rect_filled(
                        Rect::from_min_size(Pos2::ZERO, rect.size()),
                        UiColor::rgba(126, 170, 96, 70),
                        2.0,
                    );
                    ghost.paint_rect_stroke(
                        Rect::from_min_size(Pos2::ZERO, rect.size()),
                        theme.accent,
                        1.0,
                        2.0,
                    );
                    ghost.label_with_style(
                        preview
                            .path
                            .file_name()
                            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
                        UiTextStyle {
                            font: UiFont::proportional(10.0),
                            color: theme.text,
                        },
                    );
                    canvas.overlay(ghost, rect);
                }
            }
        }

        let add_menu = *self
            .add_menu
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(pos) = add_menu {
            let menu_rect = Rect::from_min_size(pos, vec2(150.0, 94.0));
            let mut panel = canvas.child_at(menu_rect);
            panel.paint_rect(
                Rect::from_min_size(Pos2::ZERO, menu_rect.size()),
                Some(theme.panel_light),
                Some((theme.grid_strong, 1.0)),
                4.0,
            );
            let mut column = panel.column(2.0, Padding::same(4.0));
            let mut action = None;
            for (id, label, kind) in [
                (
                    "add.menu.audio",
                    "Audio track",
                    notwig_core::TrackKind::Audio,
                ),
                (
                    "add.menu.instrument",
                    "Instrument track",
                    notwig_core::TrackKind::Instrument,
                ),
                (
                    "add.menu.group",
                    "Group track",
                    notwig_core::TrackKind::Group,
                ),
            ] {
                if column.button_with_id(id, label).pressed() {
                    action = Some(UiIntent::CreateTrack(kind));
                }
            }
            panel.add(column);
            canvas.overlay(panel, menu_rect);
            if let Some(action) = action {
                state.emit(action);
                *self
                    .add_menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            } else {
                let pressed = ui.input().pointer_pressed;
                let escape = ui.input().key_escape;
                let outside = pointer.is_some_and(|pos| !menu_rect.contains(pos));
                if escape || (pressed && outside) {
                    *self
                        .add_menu
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
            }
        }

        let track_menu = *self
            .track_menu
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((track_id, pos)) = track_menu {
            let menu_rect = Rect::from_min_size(pos + vec2(2.0, 2.0), vec2(170.0, 240.0));
            let mut panel = canvas.child_at(menu_rect);
            panel.paint_rect(
                Rect::from_min_size(Pos2::ZERO, menu_rect.size()),
                Some(theme.panel_light),
                Some((theme.grid_strong, 1.0)),
                4.0,
            );
            let mut column = panel.column(2.0, Padding::same(4.0));
            let mut action = None;
            let mut toggle_automation = false;
            let visible = state.automation_visible_tracks.contains(&track_id);
            if column
                .button_with_id(
                    "track.menu.automation",
                    if visible {
                        "Hide automation lanes"
                    } else {
                        "Show automation lanes"
                    },
                )
                .pressed()
            {
                toggle_automation = true;
            }
            if column
                .button_with_id("track.menu.audio", "Add audio track")
                .pressed()
            {
                action = Some(UiIntent::CreateTrack(notwig_core::TrackKind::Audio));
            }
            if column
                .button_with_id("track.menu.instrument", "Add instrument track")
                .pressed()
            {
                action = Some(UiIntent::CreateTrack(notwig_core::TrackKind::Instrument));
            }
            if column
                .button_with_id("track.menu.group", "Add group track")
                .pressed()
            {
                action = Some(UiIntent::CreateTrack(notwig_core::TrackKind::Group));
            }
            for (label, param, value_min, value_max, bipolar, default) in [
                (
                    "volume",
                    notwig_core::TrackParam::Volume,
                    -60.0,
                    6.0,
                    false,
                    0.0,
                ),
                ("pan", notwig_core::TrackParam::Pan, -1.0, 1.0, true, 0.0),
                ("mute", notwig_core::TrackParam::Mute, 0.0, 1.0, false, 0.0),
                ("solo", notwig_core::TrackParam::Solo, 0.0, 1.0, false, 0.0),
            ] {
                if column
                    .button_with_id(
                        format!("track.menu.automate.{label}"),
                        format!("Automate {label}"),
                    )
                    .pressed()
                {
                    let curve = notwig_core::Curve::from_points([notwig_core::CurvePoint::new(
                        notwig_core::TimeMus::zero(),
                        default,
                    )])
                    .unwrap_or_default();
                    action = Some(UiIntent::CreateAutomationLane {
                        lane: notwig_core::AutomationLane {
                            id: notwig_core::AutomationLaneId::from_uuid(uuid::Uuid::new_v4()),
                            track_id,
                            target: notwig_core::AutomationTarget::Track { track_id, param },
                            value_min,
                            value_max,
                            bipolar,
                            curve,
                        },
                    });
                    state.automation_visible_tracks.insert(track_id);
                }
            }
            let selected_tracks = state
                .timeline
                .selection
                .tracks
                .iter()
                .copied()
                .collect::<Vec<_>>();
            if selected_tracks.len() > 1
                && column
                    .button_with_id("track.menu.group-selected", "Group selected tracks")
                    .pressed()
            {
                action = Some(UiIntent::GroupTracks {
                    tracks: selected_tracks,
                });
            }
            if column
                .button_with_id("track.menu.delete", "Delete track")
                .pressed()
            {
                action = Some(UiIntent::DeleteTrack(track_id));
            }
            panel.add(column);
            canvas.overlay(panel, menu_rect);
            if toggle_automation {
                if visible {
                    state.automation_visible_tracks.remove(&track_id);
                } else {
                    state.automation_visible_tracks.insert(track_id);
                }
                *self
                    .track_menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            } else if let Some(action) = action {
                state.emit(action);
                *self
                    .track_menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            } else {
                let pressed = ui.input().pointer_pressed;
                let escape = ui.input().key_escape;
                let outside = pointer.is_some_and(|pos| !menu_rect.contains(pos));
                if escape || (pressed && outside) {
                    *self
                        .track_menu
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
            }
        }

        let menu_state = *self
            .menu
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((clip_id, pos)) = menu_state
            && let Some(clip) = doc.arranger.clips.get(&clip_id)
        {
            let menu_rect = Rect::from_min_size(pos + vec2(2.0, 2.0), vec2(150.0, 112.0));
            let mut panel = canvas.child_at(menu_rect);
            panel.paint_rect(
                Rect::from_min_size(Pos2::ZERO, menu_rect.size()),
                Some(theme.panel_light),
                Some((theme.grid_strong, 1.0)),
                4.0,
            );
            let mut column = panel.column(2.0, Padding::same(4.0));
            let mut action = None;
            if column
                .button_with_id("clip.menu.mute", if clip.muted { "Unmute" } else { "Mute" })
                .pressed()
            {
                action = Some(UiIntent::SetClipMuted {
                    clip_id,
                    muted: !clip.muted,
                });
            }
            if column
                .button_with_id("clip.menu.duplicate", "Duplicate")
                .pressed()
            {
                action = Some(UiIntent::DuplicateClip { clip_id });
            }
            if column
                .button_with_id("clip.menu.split", "Split at playhead")
                .pressed()
            {
                action = Some(UiIntent::SplitClip {
                    clip_id,
                    at: transport.playhead,
                });
            }
            if column
                .button_with_id("clip.menu.delete", "Delete")
                .pressed()
            {
                action = Some(UiIntent::DeleteClip(clip_id));
            }
            panel.add(column);
            canvas.overlay(panel, menu_rect);
            if let Some(action) = action {
                state.emit(action);
                *self
                    .menu
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            } else {
                let pressed = ui.input().pointer_pressed;
                let escape = ui.input().key_escape;
                let outside = pointer.is_some_and(|pos| !menu_rect.contains(pos));
                if escape || (pressed && outside) {
                    *self
                        .menu
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
                }
            }
        }

        if let Some(origin) = doc.transport.loop_range
            && doc.transport.loop_enabled
        {
            let mut preview = origin;
            let mut edit = self
                .loop_edit
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if edit.is_none()
                && pointer_pressed
                && let Some(pos) = pointer
            {
                let loop_left = state
                    .timeline
                    .viewport
                    .beat_to_x(origin.start, lane_left)
                    .clamp(lane_left, lane_left + lane_width);
                let loop_right = state
                    .timeline
                    .viewport
                    .beat_to_x(origin.end, lane_left)
                    .clamp(lane_left, lane_left + lane_width);
                let hit_rect = Rect::from_min_max(
                    Pos2::new(loop_left - 6.0, area.top() + 10.0),
                    Pos2::new(
                        loop_right.max(loop_left + 1.0) + 6.0,
                        area.top() + RULER_HEIGHT - 10.0,
                    ),
                );
                if hit_rect.contains(pos) {
                    let edge = 10.0;
                    let mode = if (pos.x - loop_left).abs() <= edge {
                        LoopEditMode::Start
                    } else if (pos.x - loop_right).abs() <= edge {
                        LoopEditMode::End
                    } else {
                        LoopEditMode::Body
                    };
                    *edit = Some(LoopEdit {
                        mode,
                        origin,
                        start_pointer: pos,
                    });
                }
            }
            if let Some(active) = *edit {
                if let Some(pos) = pointer {
                    let minimum = notwig_core::TimeMus::new(1, 16);
                    preview = match active.mode {
                        LoopEditMode::Body => {
                            let delta = f64::from(pos.x - active.start_pointer.x)
                                / f64::from(state.timeline.viewport.pixels_per_beat.max(0.001));
                            let start = snap_beat(
                                state,
                                doc,
                                crate::shell::beats_to_time(
                                    (active.origin.start.as_f64() + delta).max(0.0),
                                ),
                                ui.input().alt,
                            );
                            notwig_core::RangeMus::new(start, start + active.origin.length())
                                .unwrap_or(active.origin)
                        }
                        LoopEditMode::Start => {
                            let beat = snap_beat(
                                state,
                                doc,
                                state
                                    .timeline
                                    .viewport
                                    .x_to_beat(pos.x, lane_left)
                                    .max(notwig_core::TimeMus::zero()),
                                ui.input().alt,
                            );
                            notwig_core::RangeMus::new(
                                beat.min(active.origin.end - minimum),
                                active.origin.end,
                            )
                            .unwrap_or(active.origin)
                        }
                        LoopEditMode::End => {
                            let beat = snap_beat(
                                state,
                                doc,
                                state
                                    .timeline
                                    .viewport
                                    .x_to_beat(pos.x, lane_left)
                                    .max(notwig_core::TimeMus::zero()),
                                ui.input().alt,
                            );
                            notwig_core::RangeMus::new(
                                active.origin.start,
                                beat.max(active.origin.start + minimum),
                            )
                            .unwrap_or(active.origin)
                        }
                    };
                }
                if pointer_released {
                    state.emit(UiIntent::SetLoopRange(preview));
                    *edit = None;
                }
            }
            let start = state
                .timeline
                .viewport
                .beat_to_x(preview.start, lane_left)
                .max(lane_left);
            let end = state
                .timeline
                .viewport
                .beat_to_x(preview.end, lane_left)
                .min(lane_left + lane_width);
            if end > start {
                let rect = Rect::from_min_max(
                    Pos2::new(start, area.top() + 14.0),
                    Pos2::new(end.max(start + 1.0), area.top() + RULER_HEIGHT - 14.0),
                );
                let mut loop_ui = canvas.child_at(rect);
                loop_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgb(66, 69, 77),
                    2.0,
                );
                loop_ui.paint_rect_stroke(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgb(255, 255, 255),
                    1.0,
                    2.0,
                );
                if let Some(active) = *edit {
                    let edge_x = match active.mode {
                        LoopEditMode::Start => 0.0,
                        LoopEditMode::End => rect.width(),
                        LoopEditMode::Body => -1.0,
                    };
                    if edge_x >= 0.0 {
                        let loop_grip = Rect::from_min_size(
                            Pos2::new(edge_x - 1.0, 2.0),
                            vec2(2.0, (rect.height() - 4.0).max(2.0)),
                        );
                        loop_ui.paint_rect_filled(loop_grip, UiColor::rgb(255, 255, 255), 1.0);
                    }
                }
                canvas.overlay(loop_ui, rect);
            }
        }

        if let Some(range) = doc.transport.loop_range
            && doc.transport.loop_enabled
        {
            let start = state
                .timeline
                .viewport
                .beat_to_x(range.start, lane_left)
                .max(lane_left);
            let end = state
                .timeline
                .viewport
                .beat_to_x(range.end, lane_left)
                .min(lane_left + lane_width);
            if end > start {
                let rect =
                    Rect::from_min_max(Pos2::new(start, body_top), Pos2::new(end, area.bottom()));
                let mut loop_ui = canvas.child_at(rect);
                loop_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, rect.size()),
                    UiColor::rgba(255, 208, 122, 24),
                    0.0,
                );
                canvas.overlay(loop_ui, rect);
            }
        }

        let playhead_x = state
            .timeline
            .viewport
            .beat_to_x(transport.playhead, lane_left);
        if playhead_x >= lane_left && playhead_x <= lane_left + lane_width {
            let rect = Rect::from_min_max(
                Pos2::new(playhead_x - 1.0, body_top),
                Pos2::new(playhead_x + 1.0, area.bottom()),
            );
            let mut line = canvas.child_at(rect);
            line.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                theme.playhead,
                0.0,
            );
            canvas.overlay(line, rect);
        }

        if pointer_released {
            if let Some(active) = resize.take() {
                let beat = pointer.map_or(active.end, |pos| {
                    state.timeline.viewport.x_to_beat(pos.x, lane_left)
                });
                let bypass = ui.input().shift || ui.input().alt;
                let beat = snap_beat(state, doc, beat, bypass);
                let (start, end) = match active.edge {
                    ResizeEdge::Start => (
                        beat.max(notwig_core::TimeMus::zero())
                            .min(active.end - notwig_core::TimeMus::new(1, 16)),
                        active.end,
                    ),
                    ResizeEdge::End => (
                        active.start,
                        beat.max(active.start + notwig_core::TimeMus::new(1, 16)),
                    ),
                };
                if let Ok(range) = notwig_core::RangeMus::new(start, end) {
                    let audio_trim_start = active.edge == ResizeEdge::Start
                        && start < active.start
                        && doc.arranger.clips.get(&active.clip_id).is_some_and(|clip| {
                            matches!(clip.payload, notwig_core::ClipPayload::Audio(_))
                        });
                    if audio_trim_start {
                        state.emit(UiIntent::SetClipRange {
                            clip_id: active.clip_id,
                            range,
                        });
                    } else {
                        state.emit(UiIntent::EditClipRange {
                            clip_id: active.clip_id,
                            range,
                        });
                    }
                }
            }
            *stored_press = None;
        }
        drop(resize);
        drop(stored_press);
        ui.add(canvas);
        ui
    }
}

// Builder-based arranger region.

/// Compatibility name for `CoreArranger`.
pub type BuilderArrangerRegion = CoreArranger;

impl CoreArranger {
    pub fn draw(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        meters: &MetersView,
        ui: UiBuilder,
    ) -> UiBuilder {
        self.draw_region(state, doc, transport, meters, ui)
    }
}

#[derive(Debug, Clone, Copy)]
struct LoopEdit {
    mode: LoopEditMode,
    origin: notwig_core::RangeMus,
    start_pointer: Pos2,
}

#[derive(Debug, Clone, Copy)]
enum LoopEditMode {
    Start,
    End,
    Body,
}

#[derive(Debug)]
struct TrackDrag {
    track_id: notwig_core::TrackId,
    start: Pos2,
    target: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeEdge {
    Start,
    End,
}

#[derive(Debug)]
struct ClipResize {
    clip_id: notwig_core::ClipId,
    start: notwig_core::TimeMus,
    end: notwig_core::TimeMus,
    edge: ResizeEdge,
}

fn collect_visible_tracks(
    forest: &notwig_core::TrackForest,
    id: notwig_core::TrackId,
    depth: usize,
    collapsed: &std::collections::BTreeSet<notwig_core::TrackId>,
    out: &mut Vec<(notwig_core::TrackId, usize)>,
) {
    out.push((id, depth));
    if collapsed.contains(&id) {
        return;
    }
    for child in forest.children_of(id) {
        collect_visible_tracks(forest, *child, depth + 1, collapsed, out);
    }
}

fn track_kind_icon(kind: notwig_core::TrackKind) -> Icon {
    match kind {
        notwig_core::TrackKind::Audio => Icon::Audio,
        notwig_core::TrackKind::Instrument => Icon::Instrument,
        notwig_core::TrackKind::Group => Icon::Folder,
        notwig_core::TrackKind::BusFx | notwig_core::TrackKind::Master => Icon::Sliders,
    }
}

fn clipped_name(ui: &UiBuilder, text: &str, style: &UiTextStyle, max_width: f32) -> String {
    if ui.measure_text(text, style, f32::INFINITY).x <= max_width {
        return text.to_owned();
    }
    let mut clipped = String::new();
    for ch in text.chars() {
        let mut candidate = clipped.clone();
        candidate.push(ch);
        candidate.push('…');
        if ui.measure_text(&candidate, style, f32::INFINITY).x > max_width {
            break;
        }
        clipped.push(ch);
    }
    if clipped.is_empty() {
        "…".to_owned()
    } else {
        format!("{clipped}…")
    }
}

fn volume_fader(
    ui: &mut UiBuilder,
    id: String,
    db: f32,
    min_db: f32,
    max_db: f32,
    theme: &Theme,
) -> Option<f32> {
    let size = vec2(150.0, 12.0);
    let mut fader = ui.stack(Padding::ZERO);
    fader.paint_rect(
        Rect::from_min_size(Pos2::ZERO, size),
        Some(UiColor::rgb(15, 16, 20)),
        Some((theme.grid, 1.0)),
        3.0,
    );
    let t = ((db - min_db) / (max_db - min_db)).clamp(0.0, 1.0);
    let fill = Rect::from_min_max(Pos2::ZERO, Pos2::new(size.x * t, size.y));
    fader.paint_rect_filled(fill, UiColor::rgb(116, 67, 25), 3.0);
    if t > 0.0 {
        fader.paint_line(
            vec![
                Pos2::new(fill.right().max(1.0), 2.0),
                Pos2::new(fill.right().max(1.0), size.y - 2.0),
            ],
            UiColor::rgb(255, 145, 46),
            1.5,
            size,
        );
    }
    let zero_x = size.x * ((0.0 - min_db) / (max_db - min_db));
    fader.paint_line(
        vec![Pos2::new(zero_x, 3.0), Pos2::new(zero_x, size.y - 3.0)],
        UiColor::rgba(255, 255, 255, 50),
        1.0,
        size,
    );
    fader.set_min_size(size);
    let response = ui.add_with_response(fader, id);
    if response.dragged() {
        let delta = (response.drag_delta().x / size.x) * (max_db - min_db);
        let next = (db + delta).clamp(min_db, max_db);
        return if (next - db).abs() > 1e-9 {
            Some(next)
        } else {
            None
        };
    }
    None
}

fn track_toggle(
    ui: &mut UiBuilder,
    id: String,
    label: &str,
    active: bool,
    color: UiColor,
    theme: &Theme,
) -> teilbar_ui::Response {
    let mut chip = ui.stack(Padding::ZERO);
    let size = vec2(18.0, 16.0);
    chip.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        if active { color } else { theme.panel },
        3.0,
    );
    chip.paint_rect_stroke(Rect::from_min_size(Pos2::ZERO, size), theme.grid, 1.0, 3.0);
    chip.label_centered(
        label,
        UiTextStyle {
            font: UiFont::proportional(9.0),
            color: if active { theme.panel } else { theme.text },
        },
        size,
    );
    chip.set_min_size(size);
    ui.add_with_response(chip, id)
}

fn beat_grid_step(pixels_per_beat: f32) -> f64 {
    if pixels_per_beat >= 32.0 {
        1.0
    } else if pixels_per_beat >= 18.0 {
        2.0
    } else if pixels_per_beat >= 10.0 {
        4.0
    } else {
        0.0
    }
}

fn snap_beat(
    state: &AppUiState,
    doc: &ProjectDoc,
    beat: notwig_core::TimeMus,
    bypass: bool,
) -> notwig_core::TimeMus {
    if !state.timeline.snap.enabled || bypass {
        return beat;
    }
    let step = state.timeline.snap.step(
        state.timeline.viewport.pixels_per_beat,
        doc.meta.bar_length(),
    );
    notwig_core::snap_time(beat, step, false)
}

fn draw_grid(
    canvas: &mut UiBuilder,
    state: &AppUiState,
    doc: &ProjectDoc,
    lane_left: f32,
    lane_width: f32,
    top: f32,
    height: f32,
    theme: &Theme,
) {
    let viewport = state.timeline.viewport;
    let bar = doc.meta.bar_length().as_f64().max(f64::EPSILON);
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
        let rect = Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + 1.0, top + height));
        let mut line = canvas.child_at(rect);
        line.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, rect.size()),
            theme.grid,
            0.0,
        );
        canvas.overlay(line, rect);
    }
    let step = beat_grid_step(viewport.pixels_per_beat);
    if step > 0.0 && step < bar {
        let first = (start / step).floor() as i64;
        let last = ((start + visible) / step).ceil() as i64;
        let dim = UiColor::rgba(theme.grid.r, theme.grid.g, theme.grid.b, 90);
        for index in first..=last {
            let beat = index as f64 * step;
            if (beat / bar).fract().abs() < 1e-6 {
                continue;
            }
            let x = lane_left + ((beat - start) as f32) * viewport.pixels_per_beat;
            if x < lane_left || x > lane_left + lane_width {
                continue;
            }
            let rect = Rect::from_min_max(Pos2::new(x, top), Pos2::new(x + 1.0, top + height));
            let mut line = canvas.child_at(rect);
            line.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, rect.size()), dim, 0.0);
            canvas.overlay(line, rect);
        }
    }
}
