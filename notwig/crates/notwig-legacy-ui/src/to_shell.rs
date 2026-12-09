//! Converts legacy UI intents to the host shell intent type.

fn to_shell_target(target: crate::DropAudioTarget) -> notwig_shell::DropAudioTarget {
    match target {
        crate::DropAudioTarget::Track(id) => notwig_shell::DropAudioTarget::Track(id),
        crate::DropAudioTarget::NewTrack { index } => {
            notwig_shell::DropAudioTarget::NewTrack { index }
        }
        crate::DropAudioTarget::ClipEditor { clip_id } => {
            notwig_shell::DropAudioTarget::ClipEditor { clip_id }
        }
    }
}

fn to_shell_options(options: crate::ExportOptions) -> notwig_shell::ExportOptions {
    let format = match options.format {
        crate::ExportFormat::Wav => notwig_shell::ExportFormat::Wav,
        crate::ExportFormat::Aiff => notwig_shell::ExportFormat::Aiff,
        crate::ExportFormat::Flac => notwig_shell::ExportFormat::Flac,
        crate::ExportFormat::Mp3 => notwig_shell::ExportFormat::Mp3,
        crate::ExportFormat::Ogg => notwig_shell::ExportFormat::Ogg,
    };
    let bit_depth = match options.bit_depth {
        crate::ExportBitDepth::Int16 => notwig_shell::ExportBitDepth::Int16,
        crate::ExportBitDepth::Int24 => notwig_shell::ExportBitDepth::Int24,
        crate::ExportBitDepth::Float32 => notwig_shell::ExportBitDepth::Float32,
    };
    notwig_shell::ExportOptions {
        format,
        bit_depth,
        dither: options.dither,
        normalize: options.normalize,
        stems: options.stems,
    }
}

pub fn to_shell_intents(intents: Vec<crate::UiIntent>) -> Vec<notwig_shell::UiIntent> {
    intents
        .into_iter()
        .map(|intent| match intent {
            crate::UiIntent::Play => notwig_shell::UiIntent::Play,
            crate::UiIntent::Pause => notwig_shell::UiIntent::Pause,
            crate::UiIntent::Stop => notwig_shell::UiIntent::Stop,
            crate::UiIntent::ToggleRecord => notwig_shell::UiIntent::ToggleRecord,
            crate::UiIntent::ToggleLoop => notwig_shell::UiIntent::ToggleLoop,
            crate::UiIntent::ToggleMetronome => notwig_shell::UiIntent::ToggleMetronome,
            crate::UiIntent::SetPlayhead(a) => notwig_shell::UiIntent::SetPlayhead(a),
            crate::UiIntent::SetTempo(a) => notwig_shell::UiIntent::SetTempo(a),
            crate::UiIntent::SetTimeSignature {
                numerator,
                denominator,
            } => notwig_shell::UiIntent::SetTimeSignature {
                numerator,
                denominator,
            },
            crate::UiIntent::SetPlayStart(a) => notwig_shell::UiIntent::SetPlayStart(a),
            crate::UiIntent::SetLoopRange(a) => notwig_shell::UiIntent::SetLoopRange(a),
            crate::UiIntent::SelectTrack(a) => notwig_shell::UiIntent::SelectTrack(a),
            crate::UiIntent::SelectClip(a) => notwig_shell::UiIntent::SelectClip(a),
            crate::UiIntent::SelectDevice(a) => notwig_shell::UiIntent::SelectDevice(a),
            crate::UiIntent::CreateTrack(a) => notwig_shell::UiIntent::CreateTrack(a),
            crate::UiIntent::DeleteTrack(a) => notwig_shell::UiIntent::DeleteTrack(a),
            crate::UiIntent::DuplicateTrack(a) => notwig_shell::UiIntent::DuplicateTrack(a),
            crate::UiIntent::DeleteClip(a) => notwig_shell::UiIntent::DeleteClip(a),
            crate::UiIntent::CreateMidiClip { track_id, range } => {
                notwig_shell::UiIntent::CreateMidiClip { track_id, range }
            }
            crate::UiIntent::CreateAudioClip { track_id, range } => {
                notwig_shell::UiIntent::CreateAudioClip { track_id, range }
            }
            crate::UiIntent::EditClipRange { clip_id, range } => {
                notwig_shell::UiIntent::EditClipRange { clip_id, range }
            }
            crate::UiIntent::SetClipRange { clip_id, range } => {
                notwig_shell::UiIntent::SetClipRange { clip_id, range }
            }
            crate::UiIntent::MoveClip {
                clip_id,
                track_id,
                range,
            } => notwig_shell::UiIntent::MoveClip {
                clip_id,
                track_id,
                range,
            },
            crate::UiIntent::MoveClips { clips } => notwig_shell::UiIntent::MoveClips { clips },
            crate::UiIntent::SetClipMuted { clip_id, muted } => {
                notwig_shell::UiIntent::SetClipMuted { clip_id, muted }
            }
            crate::UiIntent::SetClipGain { clip_id, gain_db } => {
                notwig_shell::UiIntent::SetClipGain { clip_id, gain_db }
            }
            crate::UiIntent::SetClipColor { clip_id, color } => {
                notwig_shell::UiIntent::SetClipColor { clip_id, color }
            }
            crate::UiIntent::RenameClip { clip_id, name } => {
                notwig_shell::UiIntent::RenameClip { clip_id, name }
            }
            crate::UiIntent::DuplicateClip { clip_id } => {
                notwig_shell::UiIntent::DuplicateClip { clip_id }
            }
            crate::UiIntent::CopySelection { clips, time } => {
                notwig_shell::UiIntent::CopySelection { clips, time }
            }
            crate::UiIntent::CutSelection { clips, time } => {
                notwig_shell::UiIntent::CutSelection { clips, time }
            }
            crate::UiIntent::PasteClips { at } => notwig_shell::UiIntent::PasteClips { at },
            crate::UiIntent::SetClipboard(a) => notwig_shell::UiIntent::SetClipboard(a),
            crate::UiIntent::ClipboardError(a) => notwig_shell::UiIntent::ClipboardError(a),
            crate::UiIntent::DeleteSelection { clips, time } => {
                notwig_shell::UiIntent::DeleteSelection { clips, time }
            }
            crate::UiIntent::DuplicateSelection { clips, time } => {
                notwig_shell::UiIntent::DuplicateSelection { clips, time }
            }
            crate::UiIntent::MoveTimeSelection {
                range,
                tracks,
                delta,
            } => notwig_shell::UiIntent::MoveTimeSelection {
                range,
                tracks,
                delta,
            },
            crate::UiIntent::MoveTrack { id, parent, index } => {
                notwig_shell::UiIntent::MoveTrack { id, parent, index }
            }
            crate::UiIntent::SetTrackColor { track_id, color } => {
                notwig_shell::UiIntent::SetTrackColor { track_id, color }
            }
            crate::UiIntent::SetTrackComment { track_id, comment } => {
                notwig_shell::UiIntent::SetTrackComment { track_id, comment }
            }
            crate::UiIntent::RenameTrack { track_id, name } => {
                notwig_shell::UiIntent::RenameTrack { track_id, name }
            }
            crate::UiIntent::SetTrackActive { track_id, active } => {
                notwig_shell::UiIntent::SetTrackActive { track_id, active }
            }
            crate::UiIntent::SetTrackRecordArm { track_id, armed } => {
                notwig_shell::UiIntent::SetTrackRecordArm { track_id, armed }
            }
            crate::UiIntent::SetTrackInput { track_id, input } => {
                notwig_shell::UiIntent::SetTrackInput { track_id, input }
            }
            crate::UiIntent::SetTrackMonitorMode { track_id, mode } => {
                notwig_shell::UiIntent::SetTrackMonitorMode { track_id, mode }
            }
            crate::UiIntent::GroupTracks { tracks } => {
                notwig_shell::UiIntent::GroupTracks { tracks }
            }
            crate::UiIntent::JoinClips { clips } => notwig_shell::UiIntent::JoinClips { clips },
            crate::UiIntent::SplitClip { clip_id, at } => {
                notwig_shell::UiIntent::SplitClip { clip_id, at }
            }
            crate::UiIntent::SetClipSlices { clip_id, slices } => {
                notwig_shell::UiIntent::SetClipSlices { clip_id, slices }
            }
            crate::UiIntent::SetClipGainCurve { clip_id, curve } => {
                notwig_shell::UiIntent::SetClipGainCurve { clip_id, curve }
            }
            crate::UiIntent::PreviewClipGainCurve { clip_id, curve } => {
                notwig_shell::UiIntent::PreviewClipGainCurve { clip_id, curve }
            }
            crate::UiIntent::SetClipPanCurve { clip_id, curve } => {
                notwig_shell::UiIntent::SetClipPanCurve { clip_id, curve }
            }
            crate::UiIntent::PreviewClipPanCurve { clip_id, curve } => {
                notwig_shell::UiIntent::PreviewClipPanCurve { clip_id, curve }
            }
            crate::UiIntent::CreateMidiNote { clip_id, note } => {
                notwig_shell::UiIntent::CreateMidiNote { clip_id, note }
            }
            crate::UiIntent::EditMidiNotes {
                clip_id,
                notes,
                removed,
            } => notwig_shell::UiIntent::EditMidiNotes {
                clip_id,
                notes,
                removed,
            },
            crate::UiIntent::PreviewNote {
                track_id,
                note_id,
                pitch,
                velocity,
                length_mus,
            } => notwig_shell::UiIntent::PreviewNote {
                track_id,
                note_id,
                pitch,
                velocity,
                length_mus,
            },
            crate::UiIntent::ReleasePreviewNote { track_id, note_id } => {
                notwig_shell::UiIntent::ReleasePreviewNote { track_id, note_id }
            }
            crate::UiIntent::SetTrackMixer {
                track_id,
                volume_db,
                pan,
                mute,
                solo,
            } => notwig_shell::UiIntent::SetTrackMixer {
                track_id,
                volume_db,
                pan,
                mute,
                solo,
            },
            crate::UiIntent::InsertStockDevice {
                track_id,
                chain_id,
                type_id,
                kind,
                index,
            } => notwig_shell::UiIntent::InsertStockDevice {
                track_id,
                chain_id,
                type_id,
                kind,
                index,
            },
            crate::UiIntent::InsertDevice {
                track_id,
                chain_id,
                type_id,
                version,
                kind,
                index,
            } => notwig_shell::UiIntent::InsertDevice {
                track_id,
                chain_id,
                type_id,
                version,
                kind,
                index,
            },
            crate::UiIntent::InsertPlugin {
                track_id,
                chain_id,
                type_id,
                kind,
                index,
            } => notwig_shell::UiIntent::InsertPlugin {
                track_id,
                chain_id,
                type_id,
                kind,
                index,
            },
            crate::UiIntent::ImportAudio => notwig_shell::UiIntent::ImportAudio,
            crate::UiIntent::AnalyzeAudioDuration(a) => {
                notwig_shell::UiIntent::AnalyzeAudioDuration(a)
            }
            crate::UiIntent::DropAudio { path, target, at } => notwig_shell::UiIntent::DropAudio {
                path,
                target: to_shell_target(target),
                at,
            },
            crate::UiIntent::DropAudioBytes {
                name,
                bytes,
                target,
                at,
            } => notwig_shell::UiIntent::DropAudioBytes {
                name,
                bytes,
                target: to_shell_target(target),
                at,
            },
            crate::UiIntent::InsertAudioClip { track_id, asset_id } => {
                notwig_shell::UiIntent::InsertAudioClip { track_id, asset_id }
            }
            crate::UiIntent::RemoveDevice(a) => notwig_shell::UiIntent::RemoveDevice(a),
            crate::UiIntent::MoveDevice {
                device_id,
                to_chain,
                index,
            } => notwig_shell::UiIntent::MoveDevice {
                device_id,
                to_chain,
                index,
            },
            crate::UiIntent::CopyDevices(a) => notwig_shell::UiIntent::CopyDevices(a),
            crate::UiIntent::CutDevices(a) => notwig_shell::UiIntent::CutDevices(a),
            crate::UiIntent::PasteDevices {
                track_id,
                chain_id,
                index,
            } => notwig_shell::UiIntent::PasteDevices {
                track_id,
                chain_id,
                index,
            },
            crate::UiIntent::SetDeviceBypass { device_id, bypass } => {
                notwig_shell::UiIntent::SetDeviceBypass { device_id, bypass }
            }
            crate::UiIntent::SetDevicesActive { device_ids, active } => {
                notwig_shell::UiIntent::SetDevicesActive { device_ids, active }
            }
            crate::UiIntent::OpenPluginWindow { device_id } => {
                notwig_shell::UiIntent::OpenPluginWindow { device_id }
            }
            crate::UiIntent::SetParam {
                device_id,
                param_id,
                value,
            } => notwig_shell::UiIntent::SetParam {
                device_id,
                param_id,
                value,
            },
            crate::UiIntent::CreateAutomationLane { lane } => {
                notwig_shell::UiIntent::CreateAutomationLane { lane }
            }
            crate::UiIntent::SetAutomationCurve { lane_id, curve } => {
                notwig_shell::UiIntent::SetAutomationCurve { lane_id, curve }
            }
            crate::UiIntent::RelinkAsset(a) => notwig_shell::UiIntent::RelinkAsset(a),
            crate::UiIntent::RunExtensionCommand {
                command_id,
                context,
            } => notwig_shell::UiIntent::RunExtensionCommand {
                command_id,
                context,
            },
            crate::UiIntent::ApplyExtensionEffect { revision, effect } => {
                notwig_shell::UiIntent::ApplyExtensionEffect { revision, effect }
            }
            crate::UiIntent::Quit => notwig_shell::UiIntent::Quit,
            crate::UiIntent::NewProject => notwig_shell::UiIntent::NewProject,
            crate::UiIntent::CloseProject => notwig_shell::UiIntent::CloseProject,
            crate::UiIntent::OpenProject => notwig_shell::UiIntent::OpenProject,
            crate::UiIntent::OpenProjectFolder => notwig_shell::UiIntent::OpenProjectFolder,
            crate::UiIntent::OpenProjectNamed(a) => notwig_shell::UiIntent::OpenProjectNamed(a),
            crate::UiIntent::Save => notwig_shell::UiIntent::Save,
            crate::UiIntent::SaveAs => notwig_shell::UiIntent::SaveAs,
            crate::UiIntent::SaveProjectNamed(a) => notwig_shell::UiIntent::SaveProjectNamed(a),
            crate::UiIntent::CancelProjectPicker => notwig_shell::UiIntent::CancelProjectPicker,
            crate::UiIntent::DownloadProject => notwig_shell::UiIntent::DownloadProject,
            crate::UiIntent::RenderMixdownRange {
                start,
                end,
                options,
            } => notwig_shell::UiIntent::RenderMixdownRange {
                start,
                end,
                options: to_shell_options(options),
            },
            crate::UiIntent::Undo => notwig_shell::UiIntent::Undo,
            crate::UiIntent::Redo => notwig_shell::UiIntent::Redo,
            crate::UiIntent::CancelRender => notwig_shell::UiIntent::CancelRender,
            crate::UiIntent::RestartAudioEngine => notwig_shell::UiIntent::RestartAudioEngine,
            crate::UiIntent::StopAudioEngine => notwig_shell::UiIntent::StopAudioEngine,
            crate::UiIntent::SetExtensionEnabled { id, enabled } => {
                notwig_shell::UiIntent::SetExtensionEnabled { id, enabled }
            }
            crate::UiIntent::ReloadExtensions => notwig_shell::UiIntent::ReloadExtensions,
            crate::UiIntent::SetExtensionIndexes { indexes } => {
                notwig_shell::UiIntent::SetExtensionIndexes { indexes }
            }
            crate::UiIntent::RefreshExtensionIndex => notwig_shell::UiIntent::RefreshExtensionIndex,
            crate::UiIntent::InstallExtensionFromIndex { id } => {
                notwig_shell::UiIntent::InstallExtensionFromIndex { id }
            }
            crate::UiIntent::InstallExtensionZipBytes { name, bytes } => {
                notwig_shell::UiIntent::InstallExtensionZipBytes { name, bytes }
            }
            crate::UiIntent::InstallExtensionZip { path } => {
                notwig_shell::UiIntent::InstallExtensionZip { path }
            }
            crate::UiIntent::ImportExtensionZip => notwig_shell::UiIntent::ImportExtensionZip,
            crate::UiIntent::UninstallExtension { id } => {
                notwig_shell::UiIntent::UninstallExtension { id }
            }
            crate::UiIntent::ClearNotifications => notwig_shell::UiIntent::ClearNotifications,
            crate::UiIntent::ApplyAudioSettings {
                driver,
                device,
                sample_rate,
                block_size,
                low_latency_block_size,
                low_latency_monitoring,
                channels,
                master_output,
            } => notwig_shell::UiIntent::ApplyAudioSettings {
                driver,
                device,
                sample_rate,
                block_size,
                low_latency_block_size,
                low_latency_monitoring,
                channels,
                master_output,
            },
        })
        .collect()
}
