use notwig_core::protocol::CommandPayload;
use notwig_contracts::{CommandEdit, CommandEffect, CommandUiRequest, MAX_COMMAND_EDITS};

use super::{UndoPolicy, Workspace};

impl Workspace {
    pub fn apply(&mut self, payload: CommandPayload) -> Result<(), String> {
        let undo = if matches!(
            &payload,
            CommandPayload::SetTransport { .. }
                | CommandPayload::SetRecording { .. }
                | CommandPayload::Pause
                | CommandPayload::Stop
        ) {
            UndoPolicy::Skip
        } else {
            UndoPolicy::Record
        };
        let mut edit = self.begin_edit(undo);
        if let Err(err) = edit.apply(payload) {
            let message = err.to_string();
            self.error = Some(message.clone());
            return Err(message);
        }
        self.commit_edit(edit).map_err(|err| {
            let message = err.to_string();
            self.error = Some(message.clone());
            message
        })
    }

    pub fn undo(&mut self) -> Result<(), String> {
        let Some(entry) = self
            .history
            .undo_with_selection(&self.doc, self.selection.clone())
        else {
            return Ok(());
        };
        self.doc = entry.doc;
        self.selection = entry.selection;
        self.selection.prune(&self.doc);
        self.bump_edit_epoch();
        self.dirty = true;
        tracing::debug!(revision = self.doc.revision, "undid project command");
        if entry.structural {
            self.request_engine_rebuild();
        } else {
            self.sync_engine();
        }
        self.status = Some("Undo.".into());
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), String> {
        let Some(entry) = self
            .history
            .redo_with_selection(&self.doc, self.selection.clone())
        else {
            return Ok(());
        };
        self.doc = entry.doc;
        self.selection = entry.selection;
        self.selection.prune(&self.doc);
        self.bump_edit_epoch();
        self.dirty = true;
        tracing::debug!(revision = self.doc.revision, "redid project command");
        if entry.structural {
            self.request_engine_rebuild();
        } else {
            self.sync_engine();
        }
        self.status = Some("Redo.".into());
        Ok(())
    }

    /// Applies a validated extension command effect as one undo group.
    ///
    /// The caller checks the document revision before and after executing the
    /// handler. UI requests are returned for the app to apply after the edits.
    pub fn apply_command_effect(
        &mut self,
        effect: CommandEffect,
    ) -> Result<Vec<CommandUiRequest>, String> {
        match effect {
            CommandEffect::None => Ok(Vec::new()),
            CommandEffect::Error { message } => Err(message),
            CommandEffect::Apply { edits, ui } => {
                if edits.len() > MAX_COMMAND_EDITS {
                    return Err("Command returned too many edits.".into());
                }
                let mut payloads = Vec::new();
                for edit in edits {
                    match edit {
                        CommandEdit::MidiNotes {
                            clip_id,
                            notes,
                            removed,
                        } => {
                            if !removed.is_empty() {
                                payloads.push(CommandPayload::DeleteNotes {
                                    clip_id,
                                    note_ids: removed,
                                });
                            }
                            if !notes.is_empty() {
                                payloads.push(CommandPayload::SetNotes { clip_id, notes });
                            }
                        }
                        CommandEdit::AudioSlices { clip_id, slices } => {
                            payloads.push(CommandPayload::SetClipSlices { clip_id, slices });
                        }
                        CommandEdit::AudioCurves {
                            clip_id,
                            gain_curve,
                            pan_curve,
                        } => {
                            if let Some(curve) = gain_curve {
                                payloads.push(CommandPayload::SetClipGainCurve { clip_id, curve });
                            }
                            if let Some(curve) = pan_curve {
                                payloads.push(CommandPayload::SetClipPanCurve { clip_id, curve });
                            }
                        }
                        CommandEdit::ClipFields {
                            clip_id,
                            range,
                            name,
                            muted,
                            color,
                        } => {
                            if range.is_some() || name.is_some() || muted.is_some() {
                                payloads.push(CommandPayload::EditClip {
                                    clip_id,
                                    range,
                                    name,
                                    muted,
                                    content_start: None,
                                    content_length: None,
                                    audio: None,
                                });
                            }
                            if let Some(color) = color {
                                payloads.push(CommandPayload::SetClipColor { clip_id, color });
                            }
                        }
                        CommandEdit::TrackMixer {
                            track_id,
                            volume_db,
                            pan,
                            mute,
                            solo,
                        } => {
                            payloads.push(CommandPayload::SetTrackMixer {
                                id: track_id,
                                volume_db,
                                pan,
                                mute,
                                solo,
                            });
                        }
                        CommandEdit::DeviceParam {
                            device_id,
                            param_id,
                            value,
                        } => {
                            payloads.push(CommandPayload::SetParam {
                                device_id,
                                param_id,
                                value,
                                ramp: None,
                            });
                        }
                    }
                }
                self.apply_batch(payloads)?;
                Ok(ui)
            }
        }
    }

    pub fn apply_batch(&mut self, payloads: Vec<CommandPayload>) -> Result<(), String> {
        if payloads.is_empty() {
            return Ok(());
        }
        let mut edit = self.begin_edit(UndoPolicy::Record);
        for payload in payloads {
            if let Err(err) = edit.apply(payload) {
                let message = err.to_string();
                self.error = Some(message.clone());
                return Err(message);
            }
        }
        self.commit_edit(edit).map_err(|err| {
            let message = err.to_string();
            self.error = Some(message.clone());
            message
        })
    }
}
