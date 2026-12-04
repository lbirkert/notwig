use std::path::Path;
use std::sync::Arc;

use notwig_core::protocol::CommandPayload;
use notwig_core::{
    AssetId, AudioAssetBuffer, ClipId, ClipPayload, Db, Id, RangeMus, TimeMus, TrackId,
};
use notwig_ext_core::AudioWaveform;
use uuid::Uuid;

use super::{DocumentEdit, UndoPolicy, Workspace};

impl Workspace {
    pub(super) fn insert_waveform(&mut self, asset_id: AssetId, buffer: Arc<AudioAssetBuffer>) {
        Arc::make_mut(&mut self.waveforms).insert(asset_id, AudioWaveform::new(buffer));
    }

    pub(super) fn prepare_asset(&mut self) {
        let assets = Arc::new(self.assets.clone());
        self.engine_control.data_mut().set_assets(assets);
        self.engine_control.flush();
    }
}

impl Workspace {
    pub(super) fn finish_audio_recording(
        &mut self,
        track_id: TrackId,
        start: TimeMus,
        captured: AudioAssetBuffer,
    ) -> Result<ClipId, String> {
        if captured.samples.is_empty() {
            return Err("recording produced no audio".into());
        }
        let samples = if captured.channels == 2 {
            captured.samples.clone()
        } else {
            let mut stereo = Vec::with_capacity(captured.samples.len() * 2);
            for sample in &captured.samples {
                stereo.push(*sample);
                stereo.push(*sample);
            }
            stereo
        };
        let buffer = AudioAssetBuffer {
            sample_rate: captured.sample_rate,
            channels: 2,
            samples,
        };
        let duration = buffer.frame_count();
        let end = start + self.doc.tempo_map().samples_to_mus(duration);
        let range = RangeMus::new(start, end).map_err(|err| err.to_string())?;
        let asset_id = Id::<notwig_core::ids::Asset>::from_uuid(Uuid::new_v4());
        let uri = self.write_recording_asset(asset_id, &buffer)?;
        let entry = notwig_core::AssetEntry {
            id: asset_id,
            kind: notwig_core::AssetKind::Audio,
            uri,
            original_name: Some("Recording.wav".into()),
            hash: None,
            format: "wav".into(),
            sample_rate: Some(buffer.sample_rate),
            channels: Some(buffer.channels),
            duration_samples: Some(duration),
            original_sample_rate: Some(captured.sample_rate),
            original_channels: Some(captured.channels),
        };
        let buffer = Arc::new(buffer);
        self.insert_waveform(asset_id, Arc::clone(&buffer));
        self.assets.insert(asset_id, buffer);
        let clip_id = Id::<notwig_core::ids::Clip>::from_uuid(Uuid::new_v4());
        let payloads = vec![
            CommandPayload::RegisterAsset { asset_id, entry },
            CommandPayload::ClearRange { track_id, range },
            CommandPayload::CreateClip {
                id: clip_id,
                track_id,
                kind: notwig_core::ClipKind::Audio,
                range,
                payload: ClipPayload::Audio(notwig_core::AudioClipData {
                    asset_id,
                    source_start_sample: 0,
                    source_end_sample: duration,
                    gain_db: Db(0.0),
                    gain_curve: None,
                    pan_curve: None,
                    fade_in_samples: 0,
                    fade_out_samples: 0,
                    fade_shape: notwig_core::FadeShape::Linear,
                    slices: Vec::new(),
                    slices_enabled: false,
                }),
            },
            CommandPayload::EditClip {
                clip_id,
                range: None,
                name: Some(Some("Recording".into())),
                muted: None,
                content_start: None,
                content_length: None,
                audio: None,
            },
        ];
        self.apply_batch(payloads)?;
        self.prepare_asset();
        self.status = Some("Recording finished.".into());
        Ok(clip_id)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Workspace {
    fn write_recording_asset(
        &mut self,
        asset_id: AssetId,
        buffer: &AudioAssetBuffer,
    ) -> Result<String, String> {
        let (directory, uri) = if let Some(bundle) = self.bundle.clone() {
            let uri = format!("assets/{asset_id}-{}.wav", buffer.sample_rate);
            (bundle, uri)
        } else {
            let directory = std::env::temp_dir().join(format!("notwig-record-{asset_id}"));
            std::fs::create_dir_all(directory.join("pending")).map_err(|err| err.to_string())?;
            self.pending_import_dirs.insert(asset_id, directory.clone());
            let uri = format!("pending/{asset_id}.wav");
            (directory, uri)
        };
        let assets_dir = directory.join("assets");
        std::fs::create_dir_all(&assets_dir).map_err(|err| err.to_string())?;
        let path = directory.join(&uri);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        notwig_project::write_wav_f32(&path, buffer.sample_rate, buffer.channels, &buffer.samples)
            .map_err(|err| err.to_string())?;
        Ok(uri)
    }
}

#[cfg(target_arch = "wasm32")]
impl Workspace {
    #[allow(clippy::unused_self, clippy::unnecessary_wraps)]
    fn write_recording_asset(
        &mut self,
        asset_id: AssetId,
        _buffer: &AudioAssetBuffer,
    ) -> Result<String, String> {
        Ok(format!("assets/{asset_id}.wav"))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Workspace {
    pub(super) fn load_assets(&mut self) {
        self.assets.clear();
        self.waveforms = Arc::default();
        let Some(bundle) = self.bundle.clone() else {
            return;
        };
        for entry in self.doc.assets.assets.values() {
            if entry.kind != notwig_core::AssetKind::Audio {
                continue;
            }
            let path = bundle.join(&entry.uri);
            match notwig_project::decode_audio(&path) {
                Ok(buffer) => {
                    let buffer = Arc::new(buffer);
                    Arc::make_mut(&mut self.waveforms)
                        .insert(entry.id, AudioWaveform::new(Arc::clone(&buffer)));
                    self.assets.insert(entry.id, buffer);
                }
                Err(err) => {
                    self.status = Some(format!("Asset {} unavailable: {err}", entry.id));
                }
            }
        }
    }

    pub fn import_audio(&mut self, source: &Path) -> Result<AssetId, String> {
        let asset_id = Id::<notwig_core::ids::Asset>::from_uuid(Uuid::new_v4());
        let pending = self.bundle.is_none();
        let bundle = if let Some(bundle) = self.bundle.clone() {
            bundle
        } else {
            let dir = std::env::temp_dir().join(format!("notwig-import-{asset_id}"));
            std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
            self.pending_import_dirs.insert(asset_id, dir.clone());
            dir
        };
        let imported = match notwig_project::import_asset(
            source,
            &bundle,
            asset_id,
            self.doc.meta.sample_rate.value(),
        ) {
            Ok(imported) => imported,
            Err(err) => {
                if pending {
                    self.pending_import_dirs.remove(&asset_id);
                    let _ = std::fs::remove_dir_all(&bundle);
                }
                return Err(err.to_string());
            }
        };
        let buffer = Arc::new(imported.buffer);
        self.insert_waveform(asset_id, Arc::clone(&buffer));
        self.assets.insert(asset_id, buffer);
        self.apply(CommandPayload::RegisterAsset {
            asset_id,
            entry: imported.entry,
        })?;
        self.prepare_asset();
        self.status = Some(format!("Imported {}", source.display()));
        Ok(asset_id)
    }

    pub fn import_audio_at(
        &mut self,
        source: &Path,
        track_id: TrackId,
        start: notwig_core::TimeMus,
    ) -> Result<(), String> {
        let asset_id = self.import_audio(source)?;
        self.insert_audio_clip_at(track_id, asset_id, start)
    }

    pub fn import_audio_slice(
        &mut self,
        source: &Path,
        clip_id: ClipId,
        at: notwig_core::TimeMus,
    ) -> Result<(), String> {
        let asset_id = self.import_audio(source)?;
        self.add_audio_slice(clip_id, asset_id, at)
    }

    pub fn relink_asset(&mut self, asset_id: AssetId, path: &Path) -> Result<(), String> {
        let uri = path.to_string_lossy().into_owned();
        self.apply(CommandPayload::RelinkAsset { asset_id, uri })?;
        match notwig_project::decode_audio(path) {
            Ok(buffer) => {
                let buffer = Arc::new(buffer);
                self.insert_waveform(asset_id, Arc::clone(&buffer));
                self.assets.insert(asset_id, Arc::clone(&buffer));
                self.prepare_asset();
                self.status = Some(format!("Relinked asset to {}", path.display()));
                Ok(())
            }
            Err(err) => {
                self.error = Some(err.to_string());
                Err(err.to_string())
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Workspace {
    pub(super) fn persist_asset_file(
        &mut self,
        asset_id: AssetId,
        buffer: &AudioAssetBuffer,
    ) -> Result<(), String> {
        let Some(dir) = self
            .bundle
            .clone()
            .or_else(|| self.pending_import_dirs.get(&asset_id).cloned())
        else {
            return Ok(());
        };
        let assets_dir = dir.join("assets");
        std::fs::create_dir_all(&assets_dir).map_err(|err| err.to_string())?;
        let file_name = format!("{asset_id}-{}.wav", buffer.sample_rate);
        notwig_project::write_wav_f32(
            &assets_dir.join(&file_name),
            buffer.sample_rate,
            buffer.channels,
            &buffer.samples,
        )
        .map_err(|err| err.to_string())?;
        if let Some(entry) = self.doc.assets.assets.get_mut(&asset_id) {
            entry.uri = format!("assets/{file_name}");
            entry.hash = None;
        }
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
enum AudioImportPlacement {
    Clip {
        track_id: TrackId,
        start: notwig_core::TimeMus,
    },
    Slice {
        clip_id: ClipId,
        at: notwig_core::TimeMus,
    },
}

#[cfg(not(target_arch = "wasm32"))]
impl Workspace {
    pub fn stage_audio_clip_import(
        &mut self,
        source: &Path,
        track_id: TrackId,
        start: notwig_core::TimeMus,
    ) -> Result<(AssetId, std::path::PathBuf), String> {
        self.stage_audio_import(source, AudioImportPlacement::Clip { track_id, start })
    }

    pub fn stage_audio_slice_import(
        &mut self,
        source: &Path,
        clip_id: ClipId,
        at: notwig_core::TimeMus,
    ) -> Result<(AssetId, std::path::PathBuf), String> {
        self.stage_audio_import(source, AudioImportPlacement::Slice { clip_id, at })
    }

    fn stage_audio_import(
        &mut self,
        source: &Path,
        placement: AudioImportPlacement,
    ) -> Result<(AssetId, std::path::PathBuf), String> {
        let probe = notwig_project::probe_audio(source).map_err(|err| err.to_string())?;
        let project_rate = self.doc.meta.sample_rate.value();
        let duration_samples = (probe.duration_seconds * f64::from(project_rate))
            .round()
            .max(1.0) as u64;
        let asset_id = Id::<notwig_core::ids::Asset>::from_uuid(Uuid::new_v4());
        let pending = self.bundle.is_none();
        let target = if let Some(bundle) = self.bundle.clone() {
            bundle
        } else {
            let dir = std::env::temp_dir().join(format!("notwig-import-{asset_id}"));
            std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
            self.pending_import_dirs.insert(asset_id, dir.clone());
            dir
        };
        let format = source
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("audio")
            .to_ascii_lowercase();
        let entry = notwig_core::AssetEntry {
            id: asset_id,
            kind: notwig_core::AssetKind::Audio,
            uri: format!("pending/{asset_id}.{format}"),
            original_name: source
                .file_name()
                .map(|name| name.to_string_lossy().into_owned()),
            hash: None,
            format,
            sample_rate: Some(project_rate),
            channels: Some(probe.channels),
            duration_samples: Some(duration_samples),
            original_sample_rate: Some(probe.sample_rate),
            original_channels: Some(probe.channels),
        };
        let mut edit = self.begin_edit(UndoPolicy::Record);
        if let Err(err) = edit.apply(CommandPayload::RegisterAsset { asset_id, entry }) {
            if pending {
                self.pending_import_dirs.remove(&asset_id);
                let _ = std::fs::remove_dir_all(&target);
            }
            return Err(err.to_string());
        }
        let placed = match placement {
            AudioImportPlacement::Clip { track_id, start } => {
                Self::insert_audio_clip_at_into(&mut edit, track_id, asset_id, start)
            }
            AudioImportPlacement::Slice { clip_id, at } => {
                Self::add_audio_slice_into(&mut edit, clip_id, asset_id, at)
            }
        };
        if let Err(err) =
            placed.and_then(|()| self.commit_edit(edit).map_err(|err| err.to_string()))
        {
            if pending {
                self.pending_import_dirs.remove(&asset_id);
                let _ = std::fs::remove_dir_all(&target);
            }
            return Err(err);
        }
        self.pending_audio_imports.insert(asset_id);
        Ok((asset_id, target))
    }

    pub fn complete_audio_import(
        &mut self,
        asset_id: AssetId,
        imported: notwig_project::ImportedAsset,
    ) -> Result<(), String> {
        self.pending_audio_imports.remove(&asset_id);
        if !self.doc.assets.assets.contains_key(&asset_id) {
            return Ok(());
        }
        let duration = imported.entry.duration_samples.unwrap_or(0);
        let buffer = Arc::new(imported.buffer);
        self.insert_waveform(asset_id, Arc::clone(&buffer));
        self.assets.insert(asset_id, buffer);
        let mut edit = self.begin_edit(UndoPolicy::Record);
        edit.apply(CommandPayload::ReplaceAsset {
            asset_id,
            entry: imported.entry,
        })
        .map_err(|err| err.to_string())?;
        let map = self.doc.tempo_map();
        let clip_ids: Vec<ClipId> = self
            .doc
            .arranger
            .clips
            .iter()
            .filter_map(|(id, clip)| match &clip.payload {
                ClipPayload::Audio(audio) if !audio.uses_slices() && audio.asset_id == asset_id => {
                    Some(*id)
                }
                _ => None,
            })
            .collect();
        for clip_id in clip_ids {
            let Some(clip) = self.doc.arranger.clips.get(&clip_id) else {
                continue;
            };
            let end = clip.range.start + map.samples_to_mus(duration);
            if let Ok(range) = notwig_core::RangeMus::new(clip.range.start, end) {
                edit.apply(CommandPayload::EditClip {
                    clip_id,
                    range: Some(range),
                    name: None,
                    muted: None,
                    content_start: None,
                    content_length: None,
                    audio: Some(notwig_core::protocol::AudioEdit {
                        source_start_sample: None,
                        source_end_sample: Some(duration),
                        gain_db: None,
                        fade_in_samples: None,
                        fade_out_samples: None,
                    }),
                })
                .map_err(|err| err.to_string())?;
            }
        }
        self.commit_edit(edit).map_err(|err| err.to_string())?;
        self.prepare_asset();
        self.status = Some("Audio import finished.".into());
        Ok(())
    }
}

impl Workspace {
    pub fn add_audio_slice(
        &mut self,
        clip_id: ClipId,
        asset_id: AssetId,
        at: notwig_core::TimeMus,
    ) -> Result<(), String> {
        let mut edit = self.begin_edit(UndoPolicy::Record);
        Self::add_audio_slice_into(&mut edit, clip_id, asset_id, at)?;
        self.commit_edit(edit).map_err(|err| err.to_string())?;
        self.status = Some("Added audio event.".into());
        Ok(())
    }

    pub(super) fn add_audio_slice_into(
        edit: &mut DocumentEdit,
        clip_id: ClipId,
        asset_id: AssetId,
        at: notwig_core::TimeMus,
    ) -> Result<(), String> {
        let doc = edit.doc();
        let clip = doc
            .arranger
            .clips
            .get(&clip_id)
            .cloned()
            .ok_or_else(|| "clip not found".to_string())?;
        let ClipPayload::Audio(audio) = &clip.payload else {
            return Err("clip is not an audio clip".into());
        };
        let duration = doc
            .assets
            .assets
            .get(&asset_id)
            .ok_or_else(|| "asset not found".to_string())?
            .duration_samples
            .ok_or_else(|| "asset has no duration".to_string())?;
        let mut slices = if audio.uses_slices() {
            audio.slices.clone()
        } else {
            vec![notwig_core::sequencer::AudioSlice {
                id: notwig_core::SliceId::from_uuid(Uuid::new_v4()),
                start: notwig_core::TimeMus::zero(),
                source_start_sample: audio.source_start_sample,
                source_end_sample: audio.source_end_sample,
                silent_prefix_samples: 0,
                gain_db: audio.gain_db,
                asset_id: None,
            }]
        };
        let start = at.max(notwig_core::TimeMus::zero());
        slices.push(notwig_core::sequencer::AudioSlice {
            id: notwig_core::SliceId::from_uuid(Uuid::new_v4()),
            start,
            source_start_sample: 0,
            source_end_sample: duration,
            silent_prefix_samples: 0,
            gain_db: Db(0.0),
            asset_id: Some(asset_id),
        });
        edit.apply(CommandPayload::SetClipSlices { clip_id, slices })
            .map_err(|err| err.to_string())?;
        Ok(())
    }
}

#[cfg(target_arch = "wasm32")]
#[allow(clippy::unused_self, clippy::unnecessary_wraps)]
impl Workspace {
    pub fn import_audio(&mut self, _source: &Path) -> Result<AssetId, String> {
        Err("use import_audio_bytes in the browser".into())
    }

    pub fn relink_asset(&mut self, _asset_id: AssetId, _path: &Path) -> Result<(), String> {
        Err("asset relinking is not available in the browser".into())
    }

    pub(super) fn load_assets(&mut self) {}

    pub(super) fn persist_asset_file(
        &mut self,
        _asset_id: AssetId,
        _buffer: &AudioAssetBuffer,
    ) -> Result<(), String> {
        Ok(())
    }

    pub(super) fn load_assets_from_files(&mut self, files: &notwig_project::BundleFiles) {
        self.assets.clear();
        self.waveforms = Arc::default();
        for entry in self.doc.assets.assets.values() {
            if entry.kind != notwig_core::AssetKind::Audio {
                continue;
            }
            let Some(bytes) = files.get(&entry.uri) else {
                self.status = Some(format!("Asset {} is missing from the bundle.", entry.id));
                continue;
            };
            match notwig_project::decode_audio_bytes(&entry.uri, bytes.to_vec()) {
                Ok(buffer) => {
                    let buffer = Arc::new(buffer);
                    Arc::make_mut(&mut self.waveforms)
                        .insert(entry.id, AudioWaveform::new(Arc::clone(&buffer)));
                    self.assets.insert(entry.id, buffer);
                }
                Err(err) => {
                    self.status = Some(format!("Asset {} unavailable: {err}", entry.id));
                }
            }
        }
        self.prepare_asset();
    }

    pub fn import_audio_bytes(&mut self, name: &str, bytes: Vec<u8>) -> Result<AssetId, String> {
        let decoded =
            notwig_project::decode_audio_bytes(name, bytes).map_err(|err| err.to_string())?;
        if decoded.channels > 2 {
            return Err("more than two channels are not supported".into());
        }
        let project_rate = self.doc.meta.sample_rate.value();
        let converted = notwig_project::resample(
            &decoded,
            project_rate,
            notwig_project::ResampleQuality::High,
        )
        .map_err(|err| err.to_string())?;
        let channels = if converted.channels == 1 {
            2
        } else {
            converted.channels
        };
        let samples = if converted.channels == 1 {
            converted
                .samples
                .iter()
                .flat_map(|sample| [*sample, *sample])
                .collect()
        } else {
            converted.samples.clone()
        };
        let buffer = AudioAssetBuffer {
            sample_rate: project_rate,
            channels,
            samples,
        };
        let duration_samples = buffer.frame_count();
        let asset_id = Id::<notwig_core::ids::Asset>::from_uuid(Uuid::new_v4());
        let uri = format!("assets/{asset_id}.wav");
        let buffer = Arc::new(buffer);
        self.insert_waveform(asset_id, Arc::clone(&buffer));
        self.assets.insert(asset_id, buffer);
        let entry = notwig_core::AssetEntry {
            id: asset_id,
            kind: notwig_core::AssetKind::Audio,
            uri,
            original_name: Some(name.to_owned()),
            hash: None,
            format: "wav".into(),
            sample_rate: Some(project_rate),
            channels: Some(channels),
            duration_samples: Some(duration_samples),
            original_sample_rate: Some(decoded.sample_rate),
            original_channels: Some(decoded.channels),
        };
        self.apply(CommandPayload::RegisterAsset { asset_id, entry })?;
        self.prepare_asset();
        Ok(asset_id)
    }
}
