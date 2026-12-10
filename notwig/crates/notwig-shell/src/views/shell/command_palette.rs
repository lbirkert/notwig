use notwig_core::{ClipPayload, ProjectDoc};
use notwig_ext_core::{
    CommandContext, CommandFocus, CommandSelection, CommandTimeSelection,
    MAX_COMMAND_CONTEXT_NOTES, MAX_COMMAND_CONTEXT_SLICES,
};

use crate::runtime::RuntimeView;
use crate::state::OpenedEditor;

use super::AppUiState;

#[derive(Debug, Clone, Default)]
pub(crate) struct CommandPaletteState;

impl AppUiState {
    pub(crate) fn open_command_palette(&mut self) {
        self.command_palette = Some(CommandPaletteState);
    }

    pub(crate) fn command_context(
        &self,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> CommandContext {
        let focus = match self.currently_opened {
            Some(OpenedEditor::MidiEditor) => CommandFocus::MidiEditor,
            Some(OpenedEditor::ClipEditor) => CommandFocus::AudioEditor,
            Some(OpenedEditor::DeviceEditor) => CommandFocus::DeviceEditor,
            Some(OpenedEditor::AutomationEditor) | None => CommandFocus::Timeline,
        };
        let selection = &self.state.selection;
        let mut active_clip = None;
        let mut notes = Vec::new();
        let mut slices = Vec::new();
        match self.currently_opened {
            Some(OpenedEditor::MidiEditor) => {
                if let Some(editor) = &self.midi_editor {
                    active_clip = Some(editor.clip_id);
                    if let Some(clip) = doc.arranger.clips.get(&editor.clip_id)
                        && let ClipPayload::Midi(midi) = &clip.payload
                    {
                        let selected = editor.selected_note_ids();
                        notes = selected
                            .iter()
                            .take(MAX_COMMAND_CONTEXT_NOTES)
                            .filter_map(|id| midi.note(*id).cloned())
                            .collect();
                    }
                }
            }
            Some(OpenedEditor::ClipEditor) => {
                if let Some(editor) = &self.clip_editor {
                    active_clip = Some(editor.clip_id);
                    if let Some(clip) = doc.arranger.clips.get(&editor.clip_id)
                        && let ClipPayload::Audio(audio) = &clip.payload
                    {
                        let selected = editor.selected_slice_ids();
                        slices = selected
                            .iter()
                            .take(MAX_COMMAND_CONTEXT_SLICES)
                            .filter_map(|id| {
                                audio.slices.iter().find(|slice| slice.id == *id).cloned()
                            })
                            .collect();
                    }
                }
            }
            Some(OpenedEditor::DeviceEditor | OpenedEditor::AutomationEditor) | None => {}
        }
        let active_track = active_clip
            .and_then(|clip| doc.arranger.clips.get(&clip))
            .map(|clip| clip.track_id)
            .or_else(|| selection.primary_track());
        let active_device = selection.primary_device();
        let time = selection.time.as_ref().map(|time| CommandTimeSelection {
            range: time.range,
            tracks: time.tracks.iter().copied().collect(),
        });
        CommandContext {
            revision: doc.revision,
            focus,
            selection: CommandSelection {
                tracks: selection.tracks.iter().copied().collect(),
                clips: selection.clips.iter().copied().collect(),
                devices: selection.devices.iter().copied().collect(),
                time,
                notes,
                slices,
            },
            active_track,
            active_clip,
            active_device,
            playhead: runtime.playhead,
            tempo_bpm: doc.meta.tempo_bpm,
            sample_rate: runtime.dsp.sample_rate,
            snap_enabled: self.state.snap.enabled,
        }
    }
}

impl AppUiState {}
