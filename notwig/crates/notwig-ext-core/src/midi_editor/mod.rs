//! Midi editor extension definition.
//!
//! The extension draws the MIDI editor directly.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};
use uuid::Uuid;

use crate::PACK;
use crate::shell::intent::UiIntent;
use crate::state::{AppUiState, TransportView};
use notwig_core::ProjectDoc;
use teilbar::prelude::*;

use crate::midi_editor::geometry::{
    ROW_HEIGHT, TOP_PITCH, absolute_offset, clamp_pitch_scroll, pitch_for_y, y_for_pitch,
};
use crate::midi_editor::note_drag::finish_note_drag;
use crate::midi_editor::state::{NoteDrag, NoteDragMode, NoteOrigin, capped_preview_length};

const KEY_WIDTH: f32 = 56.0;
const RULER_HEIGHT: f32 = 38.0;
const VELOCITY_HEIGHT: f32 = 62.0;

/// Draws the MIDI editor.
#[teilbar_ext_trait]
pub trait MidiEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the MIDI editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, MidiEditor, count = 1)]
pub struct MidiEditorEp;

/// Core implementation: draws the midi editor directly with
/// the document, runtime and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Default)]
pub struct CoreMidiEditor {
    velocity_drag: std::sync::Arc<std::sync::Mutex<Option<VelocityDrag>>>,
    last_click: std::sync::Arc<std::sync::Mutex<Option<(f64, Pos2)>>>,
    marquee: std::sync::Arc<std::sync::Mutex<Option<Pos2>>>,
}

impl MidiEditor for CoreMidiEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = crate::state::read::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::read::<crate::state::TransportView>(cx);
        let mut ui_state = AppUiState {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
            ..Default::default()
        };
        let result = self.draw_region(&mut ui_state, &doc, &transport, ui);
        crate::state::store(cx, ui_state.shell);
        crate::state::store(cx, ui_state.timeline);
        crate::state::store(cx, ui_state.editors);
        Ok(result)
    }
}

/// Registers the midi editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(MidiEditorEp);
    pack.adds(MidiEditorEp, CoreMidiEditor::default);
}

pub(crate) mod geometry;
pub(crate) mod model;
pub(crate) mod note_drag;
pub(crate) mod state;

pub use state::MidiEditorState;

impl CoreMidiEditor {
    pub(crate) fn draw_region(
        &self,
        state: &mut AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        let Some(mut editor) = state.editors.midi_editor.take() else {
            return ui;
        };
        let Some(clip) = doc.arranger.clips.get(&editor.clip_id).cloned() else {
            state.editors.midi_editor = Some(editor);
            return ui;
        };
        let ClipPayload::Midi(midi) = &clip.payload else {
            state.editors.midi_editor = Some(editor);
            return ui;
        };
        let mut midi = midi.clone();
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let origin = ui.min_rect().min;
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
            ui.set_min_size(size);
        });

        let header = Rect::from_min_size(origin, vec2(KEY_WIDTH, height));
        let content = Rect::from_min_max(
            Pos2::new(origin.x + KEY_WIDTH, origin.y),
            Pos2::new(origin.x + width, origin.y + height),
        );
        let ruler_rect = Rect::from_min_size(content.min, vec2(content.width(), RULER_HEIGHT));
        let velocity_rect = Rect::from_min_max(
            Pos2::new(content.left(), content.bottom() - VELOCITY_HEIGHT),
            content.max,
        );
        let note_area = Rect::from_min_max(
            Pos2::new(content.left(), ruler_rect.bottom()),
            Pos2::new(content.right(), velocity_rect.top()),
        );
        ui.paint_rect_filled(header, theme.panel_light, 0.0);
        ui.paint_rect_filled(note_area, theme.panel, 0.0);
        ui.paint_rect_filled(velocity_rect, theme.panel_light, 0.0);
        if !editor.initialized {
            let average = if midi.notes.is_empty() {
                60.0
            } else {
                midi.notes
                    .iter()
                    .map(|note| f32::from(note.pitch))
                    .sum::<f32>()
                    / midi.notes.len() as f32
            };
            let visible = (note_area.height() / ROW_HEIGHT).max(1.0);
            let top_pitch = TOP_PITCH - editor.pitch_scroll;
            let bottom_pitch = top_pitch - visible;
            if average > top_pitch || average < bottom_pitch {
                editor.pitch_scroll =
                    clamp_pitch_scroll(TOP_PITCH - average - visible * 0.5, note_area.height());
            }
            editor.initialized = true;
        }
        let pointer = ui.input().pointer_pos;
        let press_origin = ui.input().pointer_press_origin;
        let pointer_released = ui.input().pointer_released;
        let pointer_pressed = ui.input().pointer_pressed;
        let pointer_down = ui.input().pointer_down;
        let now = ui.input().time;
        editor
            .preview_highlights
            .retain(|_, expiry| !expiry.is_finite() || *expiry > now);
        let key_area = Rect::from_min_max(
            Pos2::new(header.left(), note_area.top()),
            Pos2::new(header.right(), note_area.bottom()),
        );
        let mut keys_ui = ui.child_at(key_area);
        for pitch in 0..128u8 {
            let y = y_for_pitch(pitch, note_area.top(), editor.pitch_scroll) - key_area.top();
            if y < -ROW_HEIGHT || y > key_area.height() {
                continue;
            }
            let black = matches!(pitch % 12, 1 | 3 | 6 | 8 | 10);
            let key = Rect::from_min_size(
                Pos2::new(0.0, y),
                vec2(if black { KEY_WIDTH * 0.62 } else { KEY_WIDTH }, ROW_HEIGHT),
            );
            keys_ui.paint_rect(
                key,
                Some(if editor.preview_highlights.contains_key(&pitch) {
                    theme.accent
                } else if black {
                    theme.panel
                } else {
                    theme.panel_light
                }),
                Some((theme.grid, 1.0)),
                0.0,
            );
        }
        ui.overlay(keys_ui, key_area);
        if pointer_pressed
            && let Some(pos) = pointer
            && key_area.contains(pos)
        {
            let pitch = pitch_for_y(pos.y, note_area.top(), editor.pitch_scroll);
            if state
                .editors
                .midi_editor
                .as_ref()
                .is_some_and(|editor| editor.held_key.is_some_and(|(_, _, held)| held == pitch))
            {
                // Keep the current preview note.
            } else {
                let note_id = notwig_core::NoteId::from_uuid(Uuid::new_v4());
                state.emit(UiIntent::PreviewNote {
                    track_id: clip.track_id,
                    note_id,
                    pitch,
                    velocity: 0.8,
                    length_mus: Some(capped_preview_length(
                        notwig_core::TimeMus::new(1, 1),
                        doc.meta.tempo_bpm,
                    )),
                });
                editor.held_key = Some((clip.track_id, note_id, pitch));
                editor.preview_highlights.insert(pitch, f64::INFINITY);
            }
        }
        if editor.held_key.is_some() && !pointer_down {
            if let Some((track_id, note_id, pitch)) = editor.held_key.take() {
                state.emit(UiIntent::ReleasePreviewNote { track_id, note_id });
                editor.preview_highlights.remove(&pitch);
            }
        }
        let mut header_labels = ui.child_at(ruler_rect);
        header_labels.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, ruler_rect.size()),
            theme.panel_light,
            0.0,
        );
        header_labels.text(
            Pos2::new(8.0, 5.0),
            egui::Align2::LEFT_TOP,
            "MIDI EDITOR",
            UiTextStyle {
                font: UiFont::monospace(8.0),
                color: theme.text_muted,
            },
        );
        ui.overlay(header_labels, ruler_rect);
        let mut velocity_label = ui.child_at(Rect::from_min_size(
            Pos2::new(header.left(), velocity_rect.top()),
            vec2(KEY_WIDTH, 16.0),
        ));
        velocity_label.text(
            Pos2::new(8.0, 4.0),
            egui::Align2::LEFT_TOP,
            "VELOCITY",
            UiTextStyle {
                font: UiFont::monospace(8.0),
                color: theme.text_muted,
            },
        );
        ui.overlay(
            velocity_label,
            Rect::from_min_size(
                Pos2::new(header.left(), velocity_rect.top()),
                vec2(KEY_WIDTH, 16.0),
            ),
        );

        let ppb = editor.viewport.pixels_per_beat.max(0.001);
        let snap = state.timeline.snap;
        let grid = snap.step(ppb, doc.meta.bar_length());
        let content_offset = absolute_offset(clip.range.start, midi.content_start);
        let additive = ui.input().command || ui.input().shift;
        let input = ui.input();
        let command = input.command || input.ctrl;
        let copy = input.pressed_keys.contains(&egui::Key::C);
        let cut = input.pressed_keys.contains(&egui::Key::X);
        let paste = input.pressed_keys.contains(&egui::Key::V);
        let duplicate = input.pressed_keys.contains(&egui::Key::D);
        let delete = input.key_delete || input.key_backspace;
        let select_all = input.key_select_all;
        let selected_notes = midi
            .notes
            .iter()
            .filter(|note| editor.selected.contains(&note.id))
            .cloned()
            .collect::<Vec<_>>();
        if command && (copy || cut) && !selected_notes.is_empty() {
            editor.clipboard.notes.clone_from(&selected_notes);
            if cut {
                let removed = selected_notes
                    .iter()
                    .map(|note| note.id)
                    .collect::<Vec<_>>();
                midi.notes.retain(|note| !removed.contains(&note.id));
                editor.select_notes(Vec::new());
                state.emit(UiIntent::EditMidiNotes {
                    clip_id: editor.clip_id,
                    notes: Vec::new(),
                    removed,
                });
            }
        }
        if command && paste && !editor.clipboard.notes.is_empty() {
            let anchor = transport.playhead.max(clip.range.start);
            let first = editor
                .clipboard
                .notes
                .iter()
                .map(|note| note.start)
                .min()
                .unwrap_or(anchor);
            let shift = anchor - first;
            let mut pasted = Vec::with_capacity(editor.clipboard.notes.len());
            for mut note in editor.clipboard.notes.clone() {
                note.id = notwig_core::NoteId::from_uuid(Uuid::new_v4());
                note.start = note.start + shift;
                pasted.push(note);
            }
            let ids = pasted.iter().map(|note| note.id).collect::<Vec<_>>();
            midi.notes.extend(pasted.clone());
            editor.select_notes(ids);
            editor.sync_notes(&midi.notes);
            state.emit(UiIntent::EditMidiNotes {
                clip_id: editor.clip_id,
                notes: pasted,
                removed: Vec::new(),
            });
        }
        if command && duplicate && !selected_notes.is_empty() {
            let mut duplicated = Vec::with_capacity(selected_notes.len());
            for mut note in selected_notes.iter().cloned() {
                note.id = notwig_core::NoteId::from_uuid(Uuid::new_v4());
                note.start = note.start + notwig_core::TimeMus::new(1, 1);
                duplicated.push(note);
            }
            let ids = duplicated.iter().map(|note| note.id).collect::<Vec<_>>();
            midi.notes.extend(duplicated.clone());
            editor.select_notes(ids);
            editor.sync_notes(&midi.notes);
            state.emit(UiIntent::EditMidiNotes {
                clip_id: editor.clip_id,
                notes: duplicated,
                removed: Vec::new(),
            });
        }
        if command && select_all {
            editor.select_all_notes(&midi.notes);
        }
        if delete && !editor.selected.is_empty() {
            let removed = editor.selected_ids();
            midi.notes.retain(|note| !removed.contains(&note.id));
            editor.select_notes(Vec::new());
            editor.sync_notes(&midi.notes);
            state.emit(UiIntent::EditMidiNotes {
                clip_id: editor.clip_id,
                notes: Vec::new(),
                removed,
            });
        }
        let input = ui.input();
        let (left, right, up, down) = (
            input.key_left,
            input.key_right,
            input.key_up,
            input.key_down,
        );
        let delta_time = i32::from(right) - i32::from(left);
        let delta_pitch = i16::from(up) - i16::from(down);
        if (delta_time != 0 || delta_pitch != 0) && !editor.selected.is_empty() {
            let step = if delta_time < 0 {
                notwig_core::TimeMus::zero() - grid
            } else {
                grid
            };
            let mut changed = Vec::new();
            for note in &mut midi.notes {
                if !editor.selected.contains(&note.id) {
                    continue;
                }
                if delta_time != 0 {
                    note.start = (note.start + step).max(notwig_core::TimeMus::zero());
                }
                if delta_pitch != 0 {
                    note.pitch = (i16::from(note.pitch) + delta_pitch).clamp(0, 127) as u8;
                }
                changed.push(note.clone());
            }
            if !changed.is_empty() {
                editor.sync_notes(&midi.notes);
                state.emit(UiIntent::EditMidiNotes {
                    clip_id: editor.clip_id,
                    notes: changed,
                    removed: Vec::new(),
                });
            }
        }

        let mut notes_ui = ui.child_at(note_area);
        notes_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, note_area.size()),
            theme.panel,
            0.0,
        );
        for note in &midi.notes {
            let x = note_area.left()
                + (note.start.as_f64() + content_offset.as_f64() - editor.viewport.start.as_f64())
                    as f32
                    * ppb;
            let note_width = (note.length.as_f64() as f32 * ppb).max(4.0);
            let y = y_for_pitch(note.pitch, note_area.top(), editor.pitch_scroll);
            let rect = Rect::from_min_size(Pos2::new(x, y), vec2(note_width, ROW_HEIGHT - 1.0));
            if !rect.intersects(note_area) {
                continue;
            }
            let selected = editor.selected.contains(&note.id);
            let mut note_builder = notes_ui.child_at(rect);
            note_builder.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                theme.clip_midi,
                2.0,
            );
            note_builder.paint_rect_stroke(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                if selected {
                    theme.selection
                } else {
                    UiColor::rgba(0, 0, 0, 150)
                },
                if selected { 1.8 } else { 1.0 },
                2.0,
            );
            let response = notes_ui.overlay_with_response(
                note_builder,
                rect,
                format!("midi.note.{}", note.id),
            );
            if response.pressed() {
                editor.select_note(note.id, additive);
                state.emit(UiIntent::PreviewNote {
                    track_id: clip.track_id,
                    note_id: note.id,
                    pitch: note.pitch,
                    velocity: note.velocity.0,
                    length_mus: Some(note.length),
                });
            }
            let resize_start = Rect::from_min_max(
                Pos2::new(rect.left(), rect.top()),
                Pos2::new(rect.left() + 5.0, rect.bottom()),
            );
            let resize_handle = Rect::from_min_max(
                Pos2::new(rect.right() - 5.0, rect.top()),
                Pos2::new(rect.right(), rect.bottom()),
            );
            if note_width > 10.0 {
                let mut resize_start_ui = notes_ui.child_at(resize_start);
                resize_start_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, resize_start.size()),
                    theme.selection,
                    1.0,
                );
                notes_ui.overlay(resize_start_ui, resize_start);
            }
            let mut resize_ui = notes_ui.child_at(resize_handle);
            resize_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, resize_handle.size()),
                theme.selection,
                1.0,
            );
            notes_ui.overlay(resize_ui, resize_handle);
            if pointer_pressed
                && let Some(origin) = press_origin
                && (rect.contains(origin) || resize_handle.contains(origin))
            {
                let origins = if editor.selected.contains(&note.id) {
                    midi.notes
                        .iter()
                        .filter(|candidate| editor.selected.contains(&candidate.id))
                        .map(|candidate| NoteOrigin {
                            id: candidate.id,
                            start: candidate.start,
                            length: candidate.length,
                            pitch: candidate.pitch,
                        })
                        .collect()
                } else {
                    vec![NoteOrigin {
                        id: note.id,
                        start: note.start,
                        length: note.length,
                        pitch: note.pitch,
                    }]
                };
                let mode = if resize_handle.contains(origin) {
                    NoteDragMode::ResizeEnd
                } else if note_width > 10.0 && resize_start.contains(origin) {
                    NoteDragMode::ResizeStart
                } else {
                    NoteDragMode::Move
                };
                editor.drag = Some(NoteDrag {
                    note_id: note.id,
                    mode,
                    origin_pointer: origin,
                    origin_start: note.start,
                    origin_length: note.length,
                    origins,
                });
            }
        }

        let mut last_click = self
            .last_click
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let hit_note = pointer.and_then(|pos| {
            midi.notes.iter().find_map(|note| {
                let x = note_area.left()
                    + (note.start.as_f64() + content_offset.as_f64()
                        - editor.viewport.start.as_f64()) as f32
                        * ppb;
                let width = (note.length.as_f64() as f32 * ppb).max(4.0);
                let y = y_for_pitch(note.pitch, note_area.top(), editor.pitch_scroll);
                Rect::from_min_size(Pos2::new(x, y), vec2(width, ROW_HEIGHT - 1.0))
                    .contains(pos)
                    .then_some(note.id)
            })
        });
        let double_clicked = if let Some(pos) = pointer
            && pointer_pressed
            && note_area.contains(pos)
        {
            let double_clicked = last_click
                .is_some_and(|(time, last)| now - time < 0.35 && last.distance(pos) < 5.0);
            *last_click = Some((now, pos));
            double_clicked
        } else {
            false
        };
        if double_clicked
            && let Some(pos) = pointer
            && note_area.contains(pos)
        {
            if let Some(note_id) = hit_note {
                state.emit(UiIntent::EditMidiNotes {
                    clip_id: editor.clip_id,
                    notes: Vec::new(),
                    removed: vec![note_id],
                });
            } else {
                let beat = editor.viewport.x_to_beat(pos.x, note_area.left());
                let start = beat - content_offset;
                let pitch = crate::midi_editor::geometry::pitch_for_y(
                    pos.y,
                    note_area.top(),
                    editor.pitch_scroll,
                );
                let note = notwig_core::NoteEntity {
                    id: notwig_core::NoteId::from_uuid(Uuid::new_v4()),
                    pitch,
                    start: start.max(notwig_core::TimeMus::zero()),
                    length: notwig_core::TimeMus::new(1, 1),
                    velocity: notwig_core::Norm01::clamped(0.8),
                    release_velocity: None,
                    expression: std::collections::BTreeMap::new(),
                };
                state.emit(UiIntent::CreateMidiNote {
                    clip_id: editor.clip_id,
                    note,
                });
            }
        }

        let mut marquee = self
            .marquee
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if pointer_pressed
            && let Some(pos) = pointer
            && note_area.contains(pos)
            && hit_note.is_none()
        {
            let beat = editor.viewport.x_to_beat(pos.x, note_area.left()) - content_offset;
            if let Ok(range) = notwig_core::RangeMus::new(beat, beat) {
                editor.select_time(range);
            }
            *marquee = Some(pos);
        }
        if let Some(start) = *marquee
            && pointer_down
            && let Some(pos) = pointer
        {
            let rect = Rect::from_two_pos(start, pos).intersect(note_area);
            let mut selection = notes_ui.child_at(rect);
            selection.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                UiColor::rgba(255, 210, 120, 40),
                0.0,
            );
            selection.paint_rect_stroke(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                theme.selection,
                1.0,
                0.0,
            );
            notes_ui.overlay(selection, rect);
            let origin_beat = editor.viewport.x_to_beat(start.x, note_area.left()) - content_offset;
            let current_beat = editor.viewport.x_to_beat(pos.x, note_area.left()) - content_offset;
            let (range_start, range_end) = if origin_beat <= current_beat {
                (origin_beat, current_beat)
            } else {
                (current_beat, origin_beat)
            };
            editor.time_selection = notwig_core::RangeMus::new(range_start, range_end).ok();
            editor.time_selection_explicit = true;
        }
        if pointer_released && let Some(start) = marquee.take() {
            let end = pointer.unwrap_or(start);
            let selection_rect = Rect::from_two_pos(start, end);
            if selection_rect.width() > 2.0 || selection_rect.height() > 2.0 {
                let additive = ui.input().command || ui.input().shift;
                let mut ids = if additive {
                    editor.selected_ids()
                } else {
                    Vec::new()
                };
                for note in &midi.notes {
                    let x = note_area.left()
                        + (note.start.as_f64() + content_offset.as_f64()
                            - editor.viewport.start.as_f64()) as f32
                            * ppb;
                    let width = (note.length.as_f64() as f32 * ppb).max(4.0);
                    let y = y_for_pitch(note.pitch, note_area.top(), editor.pitch_scroll);
                    let rect = Rect::from_min_size(Pos2::new(x, y), vec2(width, ROW_HEIGHT - 1.0));
                    if rect.intersects(selection_rect) {
                        ids.push(note.id);
                    }
                }
                let origin_beat =
                    editor.viewport.x_to_beat(start.x, note_area.left()) - content_offset;
                let current_beat =
                    editor.viewport.x_to_beat(end.x, note_area.left()) - content_offset;
                let mut range_start = origin_beat.min(current_beat);
                let mut range_end = origin_beat.max(current_beat);
                for id in &ids {
                    if let Some(span) = editor.note_spans.get(id) {
                        range_start = range_start.min(span.start);
                        range_end = range_end.max(span.end);
                    }
                }
                if let Ok(range) = notwig_core::RangeMus::new(range_start, range_end) {
                    editor.select_marquee(ids, range);
                } else {
                    editor.select_notes(ids);
                }
            }
        }

        if pointer_released && let Some(drag) = editor.drag.take() {
            let origin = drag.origin_pointer;
            finish_note_drag(
                state,
                &mut editor,
                &mut midi,
                drag,
                pointer.unwrap_or(origin),
                ppb,
                grid,
                false,
                content_offset,
            );
        }

        ui.overlay(notes_ui, note_area);

        let mut selection_overlay = ui.child_at(note_area);
        let clip_start_x = note_area.left()
            + (clip.range.start.as_f64() - editor.viewport.start.as_f64()) as f32 * ppb;
        let clip_end_x = note_area.left()
            + (clip.range.end.as_f64() - editor.viewport.start.as_f64()) as f32 * ppb;
        if clip_start_x > note_area.left() {
            let shade = Rect::from_min_max(
                Pos2::new(note_area.left(), note_area.top()),
                Pos2::new(clip_start_x.min(note_area.right()), note_area.bottom()),
            );
            let mut shade_ui = selection_overlay.child_at(Rect::from_min_size(
                Pos2::new(shade.left() - note_area.left(), 0.0),
                shade.size(),
            ));
            shade_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, shade.size()),
                UiColor::rgba(0, 0, 0, 110),
                0.0,
            );
            selection_overlay.overlay(shade_ui, shade);
        }
        if clip_end_x < note_area.right() {
            let shade = Rect::from_min_max(
                Pos2::new(clip_end_x.max(note_area.left()), note_area.top()),
                note_area.max,
            );
            let mut shade_ui = selection_overlay.child_at(Rect::from_min_size(
                Pos2::new(shade.left() - note_area.left(), 0.0),
                shade.size(),
            ));
            shade_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, shade.size()),
                UiColor::rgba(0, 0, 0, 110),
                0.0,
            );
            selection_overlay.overlay(shade_ui, shade);
        }
        if let Some(selection) = editor.time_selection {
            let x0 = ((selection.start.as_f64() + content_offset.as_f64()
                - editor.viewport.start.as_f64()) as f32
                * ppb)
                .clamp(0.0, note_area.width());
            let x1 = ((selection.end.as_f64() + content_offset.as_f64()
                - editor.viewport.start.as_f64()) as f32
                * ppb)
                .clamp(0.0, note_area.width());
            if x1 > x0 {
                let rect = Rect::from_min_size(
                    Pos2::new(note_area.left() + x0, note_area.top()),
                    vec2(x1 - x0, note_area.height()),
                );
                let mut fill = selection_overlay.child_at(Rect::from_min_size(
                    Pos2::new(x0, 0.0),
                    vec2(x1 - x0, note_area.height()),
                ));
                fill.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, vec2(x1 - x0, note_area.height())),
                    UiColor::rgba(120, 160, 255, 70),
                    0.0,
                );
                selection_overlay.overlay(fill, rect);
                for x in [x0, x1] {
                    selection_overlay.paint_line(
                        vec![Pos2::new(x, 0.0), Pos2::new(x, note_area.height())],
                        UiColor::rgba(255, 255, 255, 190),
                        1.5,
                        note_area.size(),
                    );
                }
            }
        }
        if transport.playing {
            let x = ((transport.playhead.as_f64() - editor.viewport.start.as_f64()) as f32 * ppb)
                .clamp(0.0, note_area.width());
            selection_overlay.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, note_area.height())],
                theme.playhead,
                2.0,
                note_area.size(),
            );
        }
        ui.overlay(selection_overlay, note_area);

        let mut ruler = ui.child_at(ruler_rect);
        ruler.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, ruler_rect.size()),
            theme.panel_light,
            0.0,
        );
        let view_start = editor.viewport.start.as_f64();
        let visible_beats = f64::from(note_area.width()) / f64::from(ppb);
        let bar = doc.meta.bar_length().as_f64().max(f64::EPSILON);
        let first_bar = (view_start / bar).floor() as i64;
        let last_bar = ((view_start + visible_beats) / bar).ceil() as i64;
        for index in first_bar..=last_bar {
            let beat = index as f64 * bar;
            let x = ((beat - view_start) as f32) * ppb;
            if x < 0.0 || x > ruler_rect.width() {
                continue;
            }
            ruler.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, RULER_HEIGHT)],
                theme.grid_strong,
                1.0,
                ruler_rect.size(),
            );
            let label_rect = Rect::from_min_size(
                Pos2::new(
                    ruler_rect.left() + x + 2.0,
                    ruler_rect.top() + RULER_HEIGHT - 14.0,
                ),
                vec2(28.0, 12.0),
            );
            let mut label = ruler.child_at(label_rect);
            label.label_with_style(
                format!("{}", index + 1),
                UiTextStyle {
                    font: UiFont::proportional(9.0),
                    color: theme.text_muted,
                },
            );
            ruler.overlay(label, label_rect);
        }
        let mark = |ruler: &mut UiBuilder, range: notwig_core::RangeMus, color: UiColor| {
            let x0 =
                ((range.start.as_f64() - view_start) as f32 * ppb).clamp(0.0, ruler_rect.width());
            let x1 =
                ((range.end.as_f64() - view_start) as f32 * ppb).clamp(0.0, ruler_rect.width());
            if x1 > x0 {
                let rect = Rect::from_min_size(
                    Pos2::new(ruler_rect.left() + x0, ruler_rect.top()),
                    vec2(x1 - x0, RULER_HEIGHT),
                );
                let mut band = ruler.child_at(rect);
                band.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, rect.size()), color, 0.0);
                ruler.overlay(band, rect);
            }
        };
        if let Some(selection) = editor.time_selection {
            let shifted = notwig_core::RangeMus::new(
                selection.start + content_offset,
                selection.end + content_offset,
            );
            if let Ok(shifted) = shifted {
                mark(&mut ruler, shifted, UiColor::rgba(120, 160, 255, 70));
            }
        }
        if let Some(range) = doc.transport.loop_range
            && doc.transport.loop_enabled
        {
            mark(&mut ruler, range, UiColor::rgba(255, 208, 122, 50));
        }
        if transport.playing {
            let x = ((transport.playhead.as_f64() - view_start) as f32 * ppb)
                .clamp(0.0, ruler_rect.width());
            ruler.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, RULER_HEIGHT)],
                theme.playhead,
                2.0,
                ruler_rect.size(),
            );
        }
        let play_start_x = ((transport.play_start.as_f64() - view_start) as f32 * ppb)
            .clamp(0.0, ruler_rect.width());
        ruler.paint_line(
            vec![
                Pos2::new(play_start_x, RULER_HEIGHT * 0.5),
                Pos2::new(play_start_x, RULER_HEIGHT),
            ],
            theme.text_muted,
            1.0,
            ruler_rect.size(),
        );
        let controls_width = 126.0;
        let controls_x = (ruler_rect.width() - controls_width).max(0.0);
        if pointer_pressed
            && let Some(pos) = pointer
            && ruler_rect.contains(pos)
            && pos.x - ruler_rect.left() < controls_x - 4.0
        {
            let beat = crate::shell::beats_to_time(
                view_start + f64::from((pos.x - ruler_rect.left()) / ppb),
            );
            state.emit(UiIntent::SetPlayStart(
                beat.max(notwig_core::TimeMus::zero()),
            ));
        }
        let mut chip_x = ruler_rect.left() + controls_x;
        let mut snap_enabled = state.timeline.snap.enabled;
        if ruler_chip(
            &mut ruler,
            &mut chip_x,
            ruler_rect.top() + 2.0,
            34.0,
            "SNAP",
            snap_enabled,
            "midi.snap.enabled",
            theme,
        ) {
            snap_enabled = !snap_enabled;
            state.timeline.snap.enabled = snap_enabled;
        }
        let snap_label = notwig_ext_core::snap_step_label(grid, doc.meta.bar_length());
        if ruler_chip(
            &mut ruler,
            &mut chip_x,
            ruler_rect.top() + 2.0,
            44.0,
            &snap_label,
            false,
            "midi.snap.level",
            theme,
        ) {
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
        if ruler_chip(
            &mut ruler,
            &mut chip_x,
            ruler_rect.top() + 2.0,
            16.0,
            "◀",
            false,
            "midi.scroll.left",
            theme,
        ) {
            editor.viewport.start =
                (editor.viewport.start - doc.meta.bar_length()).max(notwig_core::TimeMus::zero());
        }
        if ruler_chip(
            &mut ruler,
            &mut chip_x,
            ruler_rect.top() + 2.0,
            16.0,
            "▶",
            false,
            "midi.scroll.right",
            theme,
        ) {
            editor.viewport.start = editor.viewport.start + doc.meta.bar_length();
        }
        ui.overlay(ruler, ruler_rect);

        let mut velocity_ui = ui.child_at(velocity_rect);
        velocity_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, velocity_rect.size()),
            theme.panel,
            0.0,
        );
        let mut velocity_drag = self
            .velocity_drag
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for note in &midi.notes {
            let x = note_area.left()
                + (note.start.as_f64() + content_offset.as_f64() - editor.viewport.start.as_f64())
                    as f32
                    * ppb;
            if x < velocity_rect.left() || x > velocity_rect.right() {
                continue;
            }
            let height = (note.velocity.0.clamp(0.0, 1.0) * VELOCITY_HEIGHT).max(1.0);
            let bar = Rect::from_min_max(
                Pos2::new(x, velocity_rect.bottom() - height),
                Pos2::new(x + 3.0, velocity_rect.bottom()),
            );
            let mut bar_ui = velocity_ui.child_at(bar);
            bar_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, bar.size()),
                if editor.selected.contains(&note.id) {
                    theme.accent
                } else {
                    theme.text_muted
                },
                0.0,
            );
            let handle = Rect::from_min_max(
                Pos2::new(x - 1.0, bar.top() - 3.0),
                Pos2::new(x + 4.0, bar.top()),
            );
            bar_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, handle.size()),
                theme.text,
                0.0,
            );
            velocity_ui.overlay(bar_ui, bar);
            if pointer_pressed
                && let Some(pos) = pointer
                && pos.x >= x - 2.0
                && pos.x <= x + 5.0
                && velocity_rect.contains(pos)
            {
                *velocity_drag = Some(VelocityDrag {
                    note_id: note.id,
                    velocity: note.velocity.0,
                });
            }
        }
        if let Some(drag) = *velocity_drag
            && let Some(pos) = pointer
            && pointer_down
            && velocity_rect.contains(pos)
        {
            let velocity = ((velocity_rect.bottom() - pos.y) / VELOCITY_HEIGHT).clamp(0.0, 1.0);
            *velocity_drag = Some(VelocityDrag {
                note_id: drag.note_id,
                velocity,
            });
            let drag_note = midi.notes.iter().find(|note| note.id == drag.note_id);
            let drag_x = drag_note.map_or(velocity_rect.left(), |note| {
                note_area.left()
                    + (note.start.as_f64() + content_offset.as_f64()
                        - editor.viewport.start.as_f64()) as f32
                        * ppb
            });
            let drag_width =
                drag_note.map_or(3.0, |note| (note.length.as_f64() as f32 * ppb).max(3.0));
            let preview = Rect::from_min_max(
                Pos2::new(drag_x, velocity_rect.bottom() - velocity * VELOCITY_HEIGHT),
                Pos2::new(drag_x + drag_width, velocity_rect.bottom()),
            );
            let mut preview_ui =
                velocity_ui.child_at(Rect::from_min_size(preview.min, preview.size()));
            preview_ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, preview.size()),
                UiColor::rgba(126, 170, 96, 90),
                0.0,
            );
            velocity_ui.overlay(preview_ui, Rect::from_min_size(preview.min, preview.size()));
        }
        if pointer_released
            && let Some(drag) = velocity_drag.take()
            && let Some(note) = midi
                .notes
                .iter()
                .find(|note| note.id == drag.note_id)
                .cloned()
        {
            let mut changed = note;
            changed.velocity = notwig_core::Norm01::clamped(drag.velocity);
            state.emit(UiIntent::EditMidiNotes {
                clip_id: editor.clip_id,
                notes: vec![changed],
                removed: Vec::new(),
            });
        }
        ui.overlay(velocity_ui, velocity_rect);
        state.editors.midi_editor = Some(editor);
        ui
    }
}

/// MIDI-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Default)]
pub struct BuilderMidiEditorRegion;

#[derive(Debug, Clone, Copy)]
struct VelocityDrag {
    note_id: notwig_core::NoteId,
    velocity: f32,
}
fn ruler_chip(
    ruler: &mut UiBuilder,
    x: &mut f32,
    y: f32,
    width: f32,
    text: &str,
    active: bool,
    id: &str,
    theme: Theme,
) -> bool {
    let rect = Rect::from_min_size(Pos2::new(*x, y), vec2(width, 16.0));
    *x += width + 4.0;
    let mut chip = ruler.child_at(rect);
    chip.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        if active {
            theme.accent_dim
        } else {
            theme.panel
        },
        2.0,
    );
    chip.label_centered(
        text,
        UiTextStyle {
            font: UiFont::proportional(9.0),
            color: if active { theme.text } else { theme.text_muted },
        },
        rect.size(),
    );
    ruler.overlay_with_response(chip, rect, id).pressed()
}
