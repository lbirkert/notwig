//! Builder-based audio-editor bottom panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};

use crate::shell::regions::AudioEditorBottomPanelRegion;
use crate::shell::ui_state::CoreUiState;
use notwig_ext_core::{ExtensionError, Task};
use teilbar_ui::UiBuilder;

use super::geometry::{edge_preview_range, finish_slice_drag};
use super::state::{AudioSubEditor, ClipEdge, ClipEdgeDrag, SliceDrag, SliceDragMode};

/// Guest-leaf key prefix for an extension audio sub-editor.
pub const AUDIO_SUB_EDITOR_LEAF_PREFIX: &str = "notwig.core.audio_sub_editor:";

/// Audio-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderAudioEditorRegion;

impl AudioEditorBottomPanelRegion for BuilderAudioEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let Some(mut editor) = state.ui.clip_editor.take() else {
            return Task::ready(Ok(ui));
        };
        let Some(clip) = state.doc.arranger.clips.get(&editor.clip_id).cloned() else {
            state.ui.clip_editor = Some(editor);
            return Task::ready(Ok(ui));
        };
        let ClipPayload::Audio(audio) = &clip.payload else {
            state.ui.clip_editor = Some(editor);
            return Task::ready(Ok(ui));
        };
        let mut audio = audio.clone();
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let origin = ui.min_rect().min;
        let mut panel = ui.stack(Padding::ZERO);
        panel.paint_rect_filled(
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
        column.label_with_style(
            format!(
                "{:?} · {:.2}–{:.2} beats · {} slice(s)",
                clip.kind,
                clip.range.start.as_f64(),
                clip.range.end.as_f64(),
                audio.slices.len()
            ),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );
        let mut surfaces = column.row(4.0, Padding::ZERO);
        for surface in AudioSubEditor::ALL {
            let selected = editor.sub_editor == surface;
            let label = if selected {
                format!("> {}", surface.label())
            } else {
                surface.label().to_owned()
            };
            if surfaces
                .button_with_id(format!("audio.sub_editor.{}", surface.label()), label)
                .pressed()
            {
                editor.sub_editor = surface;
            }
        }
        column.add(surfaces);
        panel.add(column);
        panel.set_min_size(size);
        ui.add(panel);

        let wave_height = (height - 64.0 - 56.0).max(60.0);
        let wave_rect = Rect::from_min_size(
            Pos2::new(origin.x + 10.0, origin.y + 64.0),
            vec2((width - 20.0).max(1.0), wave_height),
        );
        let mut wave = ui.child_at(wave_rect);
        wave.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, wave_rect.size()),
            theme.panel,
            0.0,
        );
        draw_wave_columns(&mut wave, state, &audio, wave_rect, &theme);

        let map = state.doc.tempo_map();
        let ppb = editor.viewport.pixels_per_beat.max(0.001);
        let snap = state.ui.state.snap;
        let grid = snap.step(ppb, state.doc.meta.bar_length());
        let duration = (clip.range.end.as_f64() - clip.range.start.as_f64()).max(f64::EPSILON);
        editor.viewport.start = editor
            .viewport
            .start
            .clamp(clip.range.start, clip.range.end);
        let view_start = editor.viewport.start;
        let pointer = state.ctx.input(|input| input.pointer.interact_pos());
        let press_origin = state.ctx.input(|input| input.pointer.press_origin());
        let pointer_released = state.ctx.input(|input| input.pointer.any_released());
        let pointer_pressed = state.ctx.input(|input| input.pointer.any_pressed());
        let pointer_down = state.ctx.input(|input| input.pointer.any_down());
        let additive = state
            .ctx
            .input(|input| input.modifiers.command || input.modifiers.shift);
        let bypass = state.ctx.input(|input| input.modifiers.alt);
        if !editor.sub_editor.is_curve() {
            let (command, copy, cut, paste, duplicate, delete, select_all) =
                state.ctx.input(|input| {
                    (
                        input.modifiers.command || input.modifiers.ctrl,
                        input.key_pressed(egui::Key::C),
                        input.key_pressed(egui::Key::X),
                        input.key_pressed(egui::Key::V),
                        input.key_pressed(egui::Key::D),
                        input.key_pressed(egui::Key::Delete)
                            || input.key_pressed(egui::Key::Backspace),
                        input.key_pressed(egui::Key::A),
                    )
                });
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
                let anchor = state.runtime.playhead.max(clip.range.start);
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
                state
                    .ui
                    .emit(crate::shell::intent::UiIntent::SetClipSlices {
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
                ) / f64::from(state.doc.meta.sample_rate.0.max(1));
                let slice_beats = slice_duration * state.doc.meta.tempo_bpm / 60.0;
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

        if let Some(editor_id) = editor.sub_editor.extension_id() {
            let wave_size = wave_rect.size();
            let mut leaf = wave.child_at(Rect::from_min_size(Pos2::ZERO, wave_size));
            leaf.guest_egui(
                format!(
                    "{}{}:{}",
                    AUDIO_SUB_EDITOR_LEAF_PREFIX, editor.clip_id, editor_id
                ),
                wave_size,
            );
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
                    let now = state.ctx.input(|input| input.time);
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
                        editor.curve_drag = Some(super::state::CurveDrag {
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
                if state
                    .ctx
                    .input(|input| input.key_pressed(egui::Key::Delete))
                    && !editor.curve_selection.is_empty()
                {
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
                let (left, right, up, down) = state.ctx.input(|input| {
                    (
                        input.key_pressed(egui::Key::ArrowLeft),
                        input.key_pressed(egui::Key::ArrowRight),
                        input.key_pressed(egui::Key::ArrowUp),
                        input.key_pressed(egui::Key::ArrowDown),
                    )
                });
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
                state
                    .ui
                    .emit(crate::shell::intent::UiIntent::PreviewClipGainCurve {
                        clip_id: editor.clip_id,
                        curve: Some(curve.clone()),
                    });
            }
            if commit {
                audio.gain_curve.clone_from(&curve);
                state
                    .ui
                    .emit(crate::shell::intent::UiIntent::SetClipGainCurve {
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
                state.ui.emit(crate::shell::intent::UiIntent::SetClipRange {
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
                state.ui,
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
        let bar_length = state.doc.meta.bar_length();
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
        if let Some(range) = state.doc.transport.loop_range
            && state.doc.transport.loop_enabled
        {
            mark(&mut ruler, range, UiColor::rgba(255, 208, 122, 50));
        }
        let playhead_x = ((state.runtime.playhead.as_f64() - view_start.as_f64()) / duration)
            as f32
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
            state
                .ui
                .emit(crate::shell::intent::UiIntent::SetPlayStart(beat));
        }
        ui.overlay(ruler, ruler_rect);

        let controls_rect = Rect::from_min_size(
            Pos2::new(wave_rect.left(), ruler_rect.bottom() + 2.0),
            vec2(wave_rect.width(), 16.0),
        );
        let mut controls = ui.child_at(controls_rect);
        let mut row = controls.row(6.0, Padding::ZERO);
        let mut snap_enabled = state.ui.state.snap.enabled;
        let _ =
            notwig_ui::widgets::checkbox(&mut row, "audio.snap.enabled", "Snap", &mut snap_enabled);
        state.ui.state.snap.enabled = snap_enabled;
        let snap_label = notwig_ext_core::snap_step_label(grid, bar_length);
        if row.button_with_id("audio.snap.level", snap_label).pressed() {
            let snap = &mut state.ui.state.snap;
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
        if row.button_with_id("audio.scroll.left", "◀").pressed() {
            editor.viewport.start = (editor.viewport.start - bar_length).max(clip.range.start);
        }
        if row.button_with_id("audio.scroll.right", "▶").pressed() {
            editor.viewport.start = (editor.viewport.start + bar_length).min(clip.range.end);
        }
        row.label_with_style(
            format!("{:.1}", view_start.as_f64()),
            UiTextStyle {
                font: UiFont::proportional(10.0),
                color: theme.text_muted,
            },
        );
        controls.add(row);
        ui.overlay(controls, controls_rect);

        ui.overlay(wave, wave_rect);
        state.ui.clip_editor = Some(editor);
        Task::ready(Ok(ui))
    }
}

fn draw_wave_columns(
    wave: &mut UiBuilder,
    state: &CoreUiState<'_>,
    audio: &notwig_core::sequencer::AudioClipData,
    wave_rect: Rect,
    theme: &Theme,
) {
    let Some(waveform) = state.runtime.waveforms.get(&audio.asset_id) else {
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
