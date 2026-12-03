//! Builder-based MIDI-editor bottom panel.

use egui::emath::{Pos2, Rect, vec2};
use notwig_core::ClipPayload;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};

use crate::regions::MidiEditorBottomPanelRegion;
use crate::ui_state::CoreUiState;
use notwig_ext_api::{ExtensionError, Task, UiBuilder};

const PANEL_HEIGHT: f32 = 200.0;

/// MIDI-editor bottom panel drawn with `UiBuilder`.
#[derive(Clone, Copy, Default)]
pub struct BuilderMidiEditorRegion;

impl MidiEditorBottomPanelRegion for BuilderMidiEditorRegion {
    fn draw(
        &self,
        state: &mut CoreUiState<'_>,
        mut ui: UiBuilder,
    ) -> Task<Result<UiBuilder, ExtensionError>> {
        let Some(editor) = state.ui.midi_editor.as_ref() else {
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
            clip.name.clone().unwrap_or_else(|| "MIDI Clip".into()),
            UiTextStyle {
                font: UiFont::proportional(15.0),
                color: theme.text,
            },
        );
        let notes = match &clip.payload {
            ClipPayload::Midi(midi) => midi.notes.len(),
            ClipPayload::Audio(_) => 0,
        };
        column.label_with_style(
            format!(
                "{:?} · {:.2}–{:.2} beats · {notes} note(s)",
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
            format!("Selected notes: {}", editor.selected_note_ids().len()),
            UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        );
        panel.add(column);
        ui.add(panel);
        Task::ready(Ok(ui))
    }
}
