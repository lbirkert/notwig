use std::collections::BTreeSet;

use notwig_core::selection::{
    AudioSelection, AutomationSelection, CurveSelection, EditorSelection, MidiSelection,
    ProjectSelection,
};
use notwig_core::{ClipPayload, Curve, ProjectDoc};

use crate::shell::views::audio_editor::AudioSubEditor;

use super::AppUiState;

impl AppUiState {
    pub fn apply_selection(&mut self, selection: &ProjectSelection) {
        self.state.selection = selection.arranger.clone();
        match &selection.editor {
            Some(EditorSelection::Midi(selection)) => {
                if let Some(editor) = &mut self.midi_editor
                    && editor.clip_id == selection.clip_id
                {
                    editor.apply_selection_snapshot(selection.notes.clone(), selection.time);
                }
            }
            Some(EditorSelection::Audio(selection)) => {
                if let Some(editor) = &mut self.clip_editor
                    && editor.clip_id == selection.clip_id
                {
                    let curve = if editor.sub_editor == AudioSubEditor::Gain {
                        selection.gain.points.iter().copied().collect()
                    } else {
                        BTreeSet::new()
                    };
                    editor.apply_selection_snapshot(
                        selection.slices.clone(),
                        selection.time,
                        curve,
                    );
                }
            }
            Some(EditorSelection::Automation(selection)) => {
                if let Some(editor) = &mut self.automation_editor
                    && editor.lane_id == selection.lane_id
                {
                    editor.apply_selection_snapshot(
                        selection.curve.points.iter().copied().collect(),
                        selection.curve.time,
                    );
                }
            }
            None => {}
        }
    }

    pub fn project_selection(&self, doc: &ProjectDoc) -> ProjectSelection {
        let mut selection = ProjectSelection {
            arranger: self.state.selection.clone(),
            editor: None,
        };
        if let Some(editor) = &self.clip_editor {
            let Some(clip) = doc.arranger.clips.get(&editor.clip_id) else {
                return selection;
            };
            let ClipPayload::Audio(audio) = &clip.payload else {
                return selection;
            };
            let (slices, time, curve) = editor.selection_snapshot();
            let empty = BTreeSet::new();
            let gain = curve_selection(
                time,
                if editor.sub_editor == AudioSubEditor::Gain {
                    &curve
                } else {
                    &empty
                },
                audio.gain_curve.as_ref(),
            );
            let pan = curve_selection(time, &empty, audio.pan_curve.as_ref());
            selection.editor = Some(EditorSelection::Audio(AudioSelection {
                clip_id: editor.clip_id,
                slices,
                time,
                gain,
                pan,
            }));
        } else if let Some(editor) = &self.midi_editor {
            let (notes, time) = editor.selection_snapshot();
            selection.editor = Some(EditorSelection::Midi(MidiSelection {
                clip_id: editor.clip_id,
                notes,
                time,
            }));
        } else if let Some(editor) = &self.automation_editor {
            let (points, time) = editor.selection_snapshot();
            selection.editor = Some(EditorSelection::Automation(AutomationSelection {
                lane_id: editor.lane_id,
                curve: CurveSelection {
                    points: {
                        let mut group = notwig_core::SelectionGroup::default();
                        for index in points {
                            group.insert(index);
                        }
                        group
                    },
                    time,
                    fingerprint: editor.curve.fingerprint(),
                },
            }));
        }
        selection
    }
}

fn curve_selection(
    time: Option<notwig_core::RangeMus>,
    points: &BTreeSet<usize>,
    curve: Option<&Curve>,
) -> CurveSelection {
    let mut selection = CurveSelection {
        time,
        ..CurveSelection::default()
    };
    for index in points {
        selection.points.insert(*index);
    }
    selection.fingerprint = curve.map_or(0, Curve::fingerprint);
    selection
}
