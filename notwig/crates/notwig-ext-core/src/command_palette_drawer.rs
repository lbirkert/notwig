use notwig_core::{ClipPayload, ProjectDoc};
use notwig_ext_core::{
    CommandContext, CommandFocus, CommandSelection, CommandTimeSelection,
    MAX_COMMAND_CONTEXT_NOTES, MAX_COMMAND_CONTEXT_SLICES,
};

use crate::shell::commands::ShortcutCommand;
use crate::shell::intent::UiIntent;
use crate::state::{
    AppCommandState, AppEditorState, AppShellState, AppTimelineState, AppUiState, DspAnalysisView,
    OpenedEditor, TransportView,
};

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct CommandPaletteState {
    query: String,
    selected: usize,
    scroll: egui::Vec2,
    focus_requested: bool,
}

pub(crate) fn command_context(
    shell: &AppShellState,
    timeline: &AppTimelineState,
    editors: &AppEditorState,
    doc: &ProjectDoc,
    transport: &TransportView,
    dsp: &DspAnalysisView,
) -> CommandContext {
    let currently_opened = shell.currently_opened;
    let focus = match currently_opened {
        Some(OpenedEditor::MidiEditor) => CommandFocus::MidiEditor,
        Some(OpenedEditor::ClipEditor) => CommandFocus::AudioEditor,
        Some(OpenedEditor::DeviceEditor) => CommandFocus::DeviceEditor,
        Some(OpenedEditor::AutomationEditor) | None => CommandFocus::Timeline,
    };
    let selection = &timeline.selection;
    let mut active_clip = None;
    let mut notes = Vec::new();
    let mut slices = Vec::new();
    match currently_opened {
        Some(OpenedEditor::MidiEditor) => {
            if let Some(editor) = &editors.midi_editor {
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
            if let Some(editor) = &editors.clip_editor {
                active_clip = Some(editor.clip_id);
                if let Some(clip) = doc.arranger.clips.get(&editor.clip_id)
                    && let ClipPayload::Audio(audio) = &clip.payload
                {
                    let selected = editor.selected_slice_ids();
                    slices = selected
                        .iter()
                        .take(MAX_COMMAND_CONTEXT_SLICES)
                        .filter_map(|id| audio.slices.iter().find(|slice| slice.id == *id).cloned())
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
        playhead: transport.playhead,
        tempo_bpm: doc.meta.tempo_bpm,
        sample_rate: dsp.sample_rate,
        snap_enabled: timeline.snap.enabled,
    }
}

struct CommandPaletteView<'a> {
    shell: &'a mut AppShellState,
    timeline: &'a AppTimelineState,
    editors: &'a AppEditorState,
    commands_state: &'a mut AppCommandState,
}

impl AppUiState {
    pub(crate) fn command_palette_builder(
        &mut self,
        ui: &mut teilbar_ui::UiBuilder,
        doc: &ProjectDoc,
        transport: &TransportView,
        dsp: &DspAnalysisView,
    ) {
        let mut view = CommandPaletteView {
            shell: &mut self.shell,
            timeline: &self.timeline,
            editors: &self.editors,
            commands_state: &mut self.commands,
        };
        view.command_palette_builder(ui, doc, transport, dsp);
    }
}

impl CommandPaletteView<'_> {
    fn emit(&mut self, intent: UiIntent) {
        self.shell.emit(intent);
    }

    fn command_context(
        &self,
        doc: &ProjectDoc,
        transport: &TransportView,
        dsp: &DspAnalysisView,
    ) -> CommandContext {
        command_context(self.shell, self.timeline, self.editors, doc, transport, dsp)
    }

    fn command_palette_builder(
        &mut self,
        ui: &mut teilbar_ui::UiBuilder,
        doc: &ProjectDoc,
        transport: &TransportView,
        dsp: &DspAnalysisView,
    ) {
        let Some(mut state) = self.commands_state.command_palette.take() else {
            return;
        };
        let context = self.command_context(doc, transport, dsp);
        let theme = notwig_ui::Theme::default();
        let screen = ui.clip_rect();
        let rect = egui::Rect::from_min_size(
            egui::pos2(screen.center().x - 260.0, screen.top() + 72.0),
            egui::vec2(520.0, 372.0),
        );
        let mut panel = ui.child_at(rect);
        let background = egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size());
        panel.paint_rect_filled(background, theme.panel, 8.0);
        panel.paint_rect_stroke(background, theme.grid_strong, 1.0, 8.0);

        if !state.focus_requested {
            panel.request_focus("palette.query");
            state.focus_requested = true;
        }
        let _ = notwig_ui::widgets::text_edit(&mut panel, "palette.query", &mut state.query);
        panel.add_space(6.0);
        panel.separator();

        let close = panel.input().key_escape;
        let mut run_builtin = None;
        let mut run_extension = None;
        let commands: Vec<_> = self
            .commands_state
            .commands
            .iter()
            .filter(|command| matches_query(&state.query, command))
            .cloned()
            .collect();
        if commands.is_empty() {
            state.selected = 0;
        } else {
            state.selected = state.selected.min(commands.len() - 1);
            if !commands[state.selected].enabled(&context)
                && let Some(index) = commands
                    .iter()
                    .position(|command| command.enabled(&context))
            {
                state.selected = index;
            }
            let delta = i32::from(panel.input().key_down) - i32::from(panel.input().key_up);
            if delta != 0
                && let Some(index) = next_enabled(&commands, &context, state.selected, delta)
            {
                state.selected = index;
            }
            if panel.input().key_enter && commands[state.selected].enabled(&context) {
                let command = &commands[state.selected];
                if let Some(builtin) = ShortcutCommand::from_id(&command.id) {
                    run_builtin = Some(builtin);
                } else {
                    run_extension = Some(command.id.clone());
                }
            }
        }

        // Keep the selected row inside the 300 px viewport.
        let row_height = 22.0;
        let selected_top = state.selected as f32 * row_height;
        let selected_bottom = selected_top + row_height;
        if selected_top < state.scroll.y {
            state.scroll.y = selected_top;
        } else if selected_bottom > state.scroll.y + 300.0 {
            state.scroll.y = selected_bottom - 300.0;
        }
        let mut scroll = state.scroll;
        notwig_ui::widgets::scroll_area(&mut panel, "palette.list", &mut scroll, 300.0, |list| {
            if commands.is_empty() {
                list.label_with_style(
                    "No matching commands.",
                    notwig_ui::ui_layout::UiTextStyle {
                        font: notwig_ui::ui_layout::UiFont::proportional(12.0),
                        color: theme.text_muted,
                    },
                );
            }
            for (index, command) in commands.iter().enumerate() {
                let binding = self
                    .commands_state
                    .shortcuts
                    .bindings_for(&command.id)
                    .iter()
                    .map(|chord| chord.label())
                    .collect::<Vec<_>>()
                    .join(", ");
                let prefix = if index == state.selected { "> " } else { "  " };
                let text = if binding.is_empty() {
                    format!("{prefix}{}  ·  {}", command.title, command.category)
                } else {
                    format!(
                        "{prefix}{}  ·  {}        {binding}",
                        command.title, command.category
                    )
                };
                let enabled = command.enabled(&context);
                let response = list.button_with_style(
                    format!("palette.{}", command.id),
                    text,
                    notwig_ui::ui_layout::UiTextStyle {
                        font: notwig_ui::ui_layout::UiFont::proportional(12.0),
                        color: if enabled {
                            theme.text
                        } else {
                            theme.text_muted
                        },
                    },
                    enabled,
                );
                if !enabled && response.hovered() {
                    notwig_ui::widgets::tooltip(
                        list,
                        &response,
                        "Not available in the current context",
                    );
                }
                if response.pressed() {
                    if let Some(builtin) = ShortcutCommand::from_id(&command.id) {
                        run_builtin = Some(builtin);
                    } else {
                        run_extension = Some(command.id.clone());
                    }
                }
            }
        });
        state.scroll = scroll;
        ui.overlay(panel, rect);

        if close {
            self.commands_state.command_palette = None;
        } else if let Some(command) = run_builtin {
            self.commands_state.command_palette = None;
            self.commands_state.pending_builtin_command = Some(command);
        } else if let Some(command_id) = run_extension {
            self.commands_state.command_palette = None;
            self.emit(UiIntent::RunExtensionCommand {
                command_id,
                context,
            });
        } else {
            self.commands_state.command_palette = Some(state);
        }
    }
}

fn next_enabled(
    commands: &[notwig_ext_core::CommandDescriptor],
    context: &CommandContext,
    current: usize,
    delta: i32,
) -> Option<usize> {
    if commands.is_empty() {
        return None;
    }
    let len = i32::try_from(commands.len()).ok()?;
    let mut index = i32::try_from(current).ok()?;
    for _ in 0..len {
        index = (index + delta.signum()).rem_euclid(len);
        let candidate = usize::try_from(index).ok()?;
        if commands[candidate].enabled(context) {
            return Some(candidate);
        }
    }
    None
}

fn matches_query(query: &str, command: &notwig_ext_core::CommandDescriptor) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    let id = command.id.to_lowercase();
    command.title.to_lowercase().contains(&query)
        || command.category.to_lowercase().contains(&query)
        || command.description.to_lowercase().contains(&query)
        || id.contains(&query)
}
