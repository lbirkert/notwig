//! Builder-based MIDI-editor bottom panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};

use crate::intent::UiIntent;
use crate::regions::MidiEditorBottomPanelRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

use super::geometry::{ROW_HEIGHT, absolute_offset, y_for_pitch};
use super::panel::finish_note_drag;
use super::state::{NoteDrag, NoteDragMode, NoteOrigin};

const PANEL_HEIGHT: f32 = 200.0;
const NOTE_AREA_HEIGHT: f32 = 96.0;
const VELOCITY_HEIGHT: f32 = 28.0;

/// MIDI-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Default)]
pub struct BuilderMidiEditorRegion {
    velocity_drag: std::sync::Arc<std::sync::Mutex<Option<VelocityDrag>>>,
}

#[derive(Clone, Copy)]
struct VelocityDrag {
    note_id: notwig_core::NoteId,
    velocity: f32,
}

impl MidiEditorBottomPanelRegion for BuilderMidiEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let Some(mut editor) = state.ui.midi_editor.take() else {
            return Task::ready(Ok(ui));
        };
        let Some(clip) = state.doc.arranger.clips.get(&editor.clip_id).cloned() else {
            state.ui.midi_editor = Some(editor);
            return Task::ready(Ok(ui));
        };
        let ClipPayload::Midi(midi) = &clip.payload else {
            state.ui.midi_editor = Some(editor);
            return Task::ready(Ok(ui));
        };
        let mut midi = midi.clone();
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let size = vec2(width, PANEL_HEIGHT);
        let origin = ui.min_rect().min;
        let mut panel = ui.stack(Padding::ZERO);
        panel.rect_filled(
            Rect::from_min_size(Pos2::ZERO, size),
            theme.panel_light,
            0.0,
        );
        let mut column = panel.column(6.0, Padding::same(10.0));
        column.label_with_style(
            clip.name.clone().unwrap_or_else(|| "MIDI Clip".into()),
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );
        column.label_with_style(
            format!(
                "{:?} · {:.2}–{:.2} beats · {} note(s) · {} selected",
                clip.kind,
                clip.range.start.as_f64(),
                clip.range.end.as_f64(),
                midi.notes.len(),
                editor.selected_ids().len()
            ),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );
        panel.add(column);
        ui.add(panel);

        let note_area = Rect::from_min_size(
            Pos2::new(origin.x + 10.0, origin.y + 64.0),
            vec2((width - 20.0).max(1.0), NOTE_AREA_HEIGHT),
        );
        let mut notes_ui = ui.child_at(note_area);
        notes_ui.rect_filled(
            Rect::from_min_size(Pos2::ZERO, note_area.size()),
            theme.panel,
            0.0,
        );
        let ppb = editor.viewport.pixels_per_beat.max(0.001);
        let snap = state.ui.state.snap;
        let grid = snap.step(ppb, state.doc.meta.bar_length());
        let content_offset = absolute_offset(clip.range.start, midi.content_start);
        let pointer = state.ctx.input(|input| input.pointer.interact_pos());
        let press_origin = state.ctx.input(|input| input.pointer.press_origin());
        let pointer_released = state.ctx.input(|input| input.pointer.any_released());
        let pointer_pressed = state.ctx.input(|input| input.pointer.any_pressed());
        let pointer_down = state.ctx.input(|input| input.pointer.any_down());
        let additive = state
            .ctx
            .input(|input| input.modifiers.command || input.modifiers.shift);

        for note in &midi.notes {
            let x = note_area.left()
                + (note.start.as_f64() - editor.viewport.start.as_f64()) as f32 * ppb;
            let note_width = (note.length.as_f64() as f32 * ppb).max(4.0);
            let y = y_for_pitch(note.pitch, note_area.top(), editor.pitch_scroll);
            let rect = Rect::from_min_size(Pos2::new(x, y), vec2(note_width, ROW_HEIGHT - 1.0));
            if !rect.intersects(note_area) {
                continue;
            }
            let selected = editor.selected.contains(&note.id);
            let mut note_builder = notes_ui.child_at(rect);
            note_builder.rect_filled(
                Rect::from_min_size(Pos2::ZERO, rect.size()),
                if selected {
                    theme.accent
                } else {
                    UiColor::rgba(126, 170, 96, 220)
                },
                2.0,
            );
            let response = notes_ui.overlay_with_response(
                note_builder,
                rect,
                format!("midi.note.{}", note.id),
            );
            if response.pressed() {
                editor.select_note(note.id, additive);
            }
            if pointer_pressed
                && let Some(origin) = press_origin
                && rect.contains(origin)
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
                editor.drag = Some(NoteDrag {
                    note_id: note.id,
                    mode: NoteDragMode::Move,
                    origin_pointer: origin,
                    origin_start: note.start,
                    origin_length: note.length,
                    origins,
                });
            }
        }

        if pointer_released && let Some(drag) = editor.drag.take() {
            let origin = drag.origin_pointer;
            finish_note_drag(
                state.ui,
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

        let velocity_rect = Rect::from_min_size(
            Pos2::new(origin.x + 10.0, origin.y + 64.0 + NOTE_AREA_HEIGHT + 4.0),
            vec2((width - 20.0).max(1.0), VELOCITY_HEIGHT),
        );
        let mut velocity_ui = ui.child_at(velocity_rect);
        velocity_ui.rect_filled(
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
                + (note.start.as_f64() - editor.viewport.start.as_f64()) as f32 * ppb;
            if x < velocity_rect.left() || x > velocity_rect.right() {
                continue;
            }
            let height = (note.velocity.0.clamp(0.0, 1.0) * VELOCITY_HEIGHT).max(1.0);
            let bar = Rect::from_min_max(
                Pos2::new(x, velocity_rect.bottom() - height),
                Pos2::new(x + 3.0, velocity_rect.bottom()),
            );
            let mut bar_ui = velocity_ui.child_at(bar);
            bar_ui.rect_filled(
                Rect::from_min_size(Pos2::ZERO, bar.size()),
                if editor.selected.contains(&note.id) {
                    theme.accent
                } else {
                    theme.text_muted
                },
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
            let preview = Rect::from_min_max(
                Pos2::new(0.0, velocity_rect.height() - velocity * VELOCITY_HEIGHT),
                Pos2::new(velocity_rect.width(), velocity_rect.height()),
            );
            let mut preview_ui = velocity_ui.child_at(Rect::from_min_size(
                Pos2::new(0.0, preview.top()),
                vec2(velocity_rect.width(), preview.height()),
            ));
            preview_ui.rect_filled(
                Rect::from_min_size(Pos2::ZERO, preview.size()),
                UiColor::rgba(126, 170, 96, 90),
                0.0,
            );
            velocity_ui.overlay(
                preview_ui,
                Rect::from_min_size(Pos2::new(0.0, preview.top()), preview.size()),
            );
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
            state.ui.emit(UiIntent::EditMidiNotes {
                clip_id: editor.clip_id,
                notes: vec![changed],
                removed: Vec::new(),
            });
        }
        ui.overlay(velocity_ui, velocity_rect);
        state.ui.midi_editor = Some(editor);
        Task::ready(Ok(ui))
    }
}
