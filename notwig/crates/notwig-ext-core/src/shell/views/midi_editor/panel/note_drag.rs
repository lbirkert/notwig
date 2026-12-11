use notwig_core::edit;
use notwig_core::{MidiClipData, NoteId, RangeMus, TimeMus};

use super::super::geometry::{ROW_HEIGHT, clamp_pitch_shift, clamp_time_shift, snapped_shift};
use super::super::model::{MidiModel, Pitch, apply_note_lowered, lower_note_plan};
use super::super::state::{MidiEditorState, NoteDrag, NoteDragMode};
use crate::shell::shell::AppUiState;

#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_note_drag(
    ui: &mut AppUiState,
    state: &mut MidiEditorState,
    midi: &mut MidiClipData,
    drag: NoteDrag,
    release: egui::Pos2,
    ppb: f32,
    grid: TimeMus,
    bypass: bool,
    offset: TimeMus,
) {
    let delta = f64::from(release.x - drag.origin_pointer.x) / f64::from(ppb.max(0.001));
    let model = MidiModel::new(midi);
    let plan = match drag.mode {
        NoteDragMode::Move => {
            let shift = clamp_time_shift(
                snapped_shift(drag.origin_start, offset, delta, grid, bypass),
                &drag.origins,
                midi.length,
            );
            let pitches: Vec<u8> = drag.origins.iter().map(|origin| origin.pitch).collect();
            let pitch_shift = clamp_pitch_shift(
                -((release.y - drag.origin_pointer.y) / ROW_HEIGHT).round() as i32,
                &pitches,
            );
            let moves: Vec<edit::ObjectMove<Pitch, NoteId>> = drag
                .origins
                .iter()
                .filter_map(|origin| {
                    let start = origin.start + shift;
                    let end = start + origin.length;
                    let lane = Pitch((i32::from(origin.pitch) + pitch_shift).clamp(0, 127) as u8);
                    RangeMus::new(start, end).ok().map(|span| edit::ObjectMove {
                        object: origin.id,
                        lane,
                        span,
                    })
                })
                .collect();
            edit::relocate_objects(&model, &moves)
        }
        NoteDragMode::ResizeStart => {
            let target =
                drag.origin_start + snapped_shift(drag.origin_start, offset, delta, grid, bypass);
            edit::trim_object(&model, drag.note_id, edit::Edge::Start, target)
        }
        NoteDragMode::ResizeEnd => {
            let target = drag.origin_start
                + drag.origin_length
                + snapped_shift(
                    drag.origin_start + drag.origin_length,
                    offset,
                    delta,
                    grid,
                    bypass,
                );
            edit::trim_object(&model, drag.note_id, edit::Edge::End, target)
        }
    };
    if let Ok(plan) = plan {
        let lowered = lower_note_plan(midi.length, &midi.notes, plan);
        apply_note_lowered(ui, state, midi, lowered);
    }
    state.drag = None;
}
