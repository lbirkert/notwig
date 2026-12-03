//! Builder-based MIDI-editor bottom panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};

use crate::regions::MidiEditorBottomPanelRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

use super::geometry::{ROW_HEIGHT, absolute_offset, y_for_pitch};
use super::panel::finish_note_drag;
use super::state::{NoteDrag, NoteDragMode, NoteOrigin};

const PANEL_HEIGHT: f32 = 200.0;
const NOTE_AREA_HEIGHT: f32 = 120.0;

/// MIDI-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderMidiEditorRegion;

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
        state.ui.midi_editor = Some(editor);
        Task::ready(Ok(ui))
    }
}
