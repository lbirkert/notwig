use std::path::PathBuf;
use std::sync::mpsc;

use notwig_ext_core::NotificationKind;

use super::NotwigApp;

pub(super) struct RenderJob {
    pub(super) session: RenderSession,
    pub(super) output: Vec<f32>,
    pub(super) path: PathBuf,
    pub(super) options: notwig_project::ExportOptions,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct RenderEncodeResult {
    total_frames: usize,
    path: PathBuf,
    result: Result<(), String>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct StemsRenderResult {
    pub(super) directory: PathBuf,
    pub(super) result: Result<Vec<(PathBuf, usize)>, String>,
}

pub(super) const RENDER_ENCODING_NOTIFICATION_TAG: &str = "render-encoding";

use crate::workspace::RenderSession;

impl NotwigApp {
    pub(super) fn advance_render(&mut self) {
        let Some(mut job) = self.render_job.take() else {
            self.ui.render.render_progress = None;
            self.render_playhead = None;
            return;
        };
        let total = job.session.total_frames();
        let mut error = None;
        let mut budget = 8;
        while budget > 0 && job.output.len() / 2 < total {
            let frames = (total - job.output.len() / 2).min(4096);
            match job.session.render_block(frames) {
                Ok(block) => job.output.extend(block),
                Err(err) => {
                    error = Some(err);
                    break;
                }
            }
            budget -= 1;
        }
        if let Some(err) = error {
            tracing::warn!(%err, "mixdown render failed");
            self.notify_error(err);
            self.ui.render.render_progress = None;
            self.render_playhead = None;
            return;
        }
        let done = job.output.len() / 2;
        let progress = (done as f32 / total.max(1) as f32).min(1.0);
        self.ui.render.render_progress = Some(progress);
        self.render_playhead = Some(
            self.workspace
                .doc
                .tempo_map()
                .samples_to_mus(job.session.start_sample.saturating_add(done as u64)),
        );
        if done >= total {
            job.output.truncate(total * 2);
            #[cfg(not(target_arch = "wasm32"))]
            {
                let path = job.path;
                let sample_rate = job.session.sample_rate;
                let options = job.options;
                let output = job.output;
                let (tx, rx) = mpsc::channel();
                std::thread::spawn(move || {
                    let result =
                        notwig_project::write_audio_export(&path, sample_rate, 2, &output, options)
                            .map_err(|err| err.to_string());
                    let _ = tx.send(RenderEncodeResult {
                        total_frames: total,
                        path,
                        result,
                    });
                });
                self.render_encode_rx = Some(rx);
                self.ui.shell.notify_persistent_indeterminate(
                    NotificationKind::Info,
                    "Encoding audio…",
                    RENDER_ENCODING_NOTIFICATION_TAG,
                );
            }
            #[cfg(target_arch = "wasm32")]
            {
                self.pending_web_encode = Some(job);
                self.ui.shell.notify_persistent_indeterminate(
                    NotificationKind::Info,
                    "Encoding audio…",
                    RENDER_ENCODING_NOTIFICATION_TAG,
                );
            }
            self.ui.render.render_progress = None;
            self.render_playhead = None;
        } else {
            self.render_job = Some(job);
        }
    }

    pub(super) fn render_busy(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.render_job.is_some()
                || self.render_encode_rx.is_some()
                || self.stems_render_rx.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.render_job.is_some() || self.pending_web_encode.is_some()
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn poll_render_encode(&mut self) {
        let received = match self.render_encode_rx.as_ref() {
            Some(rx) => rx.try_recv(),
            None => return,
        };
        match received {
            Ok(encoded) => {
                self.render_encode_rx = None;
                self.ui
                    .shell
                    .remove_notification_by_tag(RENDER_ENCODING_NOTIFICATION_TAG);
                match encoded.result {
                    Ok(()) => {
                        tracing::info!(
                            path = %encoded.path.display(),
                            frames = encoded.total_frames,
                            "rendered mixdown"
                        );
                        self.notify_info(format!(
                            "Rendered {} frames to {}",
                            encoded.total_frames,
                            encoded.path.display()
                        ));
                    }
                    Err(err) => {
                        tracing::warn!(%err, "mixdown encoding failed");
                        self.notify_error(err);
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.render_encode_rx = None;
                self.ui
                    .shell
                    .remove_notification_by_tag(RENDER_ENCODING_NOTIFICATION_TAG);
                self.notify_error("Audio encoding stopped unexpectedly.".into());
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn poll_stems_render(&mut self) {
        let received = match self.stems_render_rx.as_ref() {
            Some(rx) => rx.try_recv(),
            None => return,
        };
        match received {
            Ok(completed) => {
                self.stems_render_rx = None;
                self.ui
                    .shell
                    .remove_notification_by_tag(RENDER_ENCODING_NOTIFICATION_TAG);
                match completed.result {
                    Ok(stems) => {
                        tracing::info!(
                            directory = %completed.directory.display(),
                            count = stems.len(),
                            "rendered stems"
                        );
                        self.notify_info(format!(
                            "Rendered {} stems to {}",
                            stems.len(),
                            completed.directory.display()
                        ));
                    }
                    Err(err) => {
                        tracing::warn!(%err, "stem rendering failed");
                        self.notify_error(err);
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.stems_render_rx = None;
                self.ui
                    .shell
                    .remove_notification_by_tag(RENDER_ENCODING_NOTIFICATION_TAG);
                self.notify_error("Stem rendering stopped unexpectedly.".into());
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn poll_web_encode(&mut self) {
        let Some(job) = self.pending_web_encode.take() else {
            return;
        };
        let total = job.session.total_frames();
        self.ui
            .shell
            .remove_notification_by_tag(RENDER_ENCODING_NOTIFICATION_TAG);
        match notwig_project::encode_audio_export(
            job.session.sample_rate,
            2,
            &job.output,
            job.options,
        ) {
            Ok(bytes) => {
                let name = job
                    .path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("mixdown.wav");
                match crate::web::storage::download_bytes(
                    name,
                    export_mime(job.options.format),
                    &bytes,
                ) {
                    Ok(()) => {
                        tracing::info!(path = %job.path.display(), frames = total, "rendered browser mixdown");
                        self.notify_info(format!("Rendered {total} frames."));
                    }
                    Err(error) => {
                        tracing::warn!(%error, "browser mixdown download failed");
                        self.notify_error(error);
                    }
                }
            }
            Err(error) => {
                tracing::warn!(%error, "browser mixdown encoding failed");
                self.notify_error(error.to_string());
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn export_mime(format: notwig_project::ExportFormat) -> &'static str {
    match format {
        notwig_project::ExportFormat::Wav => "audio/wav",
        notwig_project::ExportFormat::Aiff => "audio/aiff",
        notwig_project::ExportFormat::Flac => "audio/flac",
        notwig_project::ExportFormat::Mp3 => "audio/mpeg",
        notwig_project::ExportFormat::Ogg => "audio/ogg",
    }
}

pub(super) fn export_options(
    options: notwig_ext_core::ExportOptions,
) -> notwig_project::ExportOptions {
    notwig_project::ExportOptions {
        format: match options.format {
            notwig_ext_core::ExportFormat::Wav => notwig_project::ExportFormat::Wav,
            notwig_ext_core::ExportFormat::Aiff => notwig_project::ExportFormat::Aiff,
            notwig_ext_core::ExportFormat::Flac => notwig_project::ExportFormat::Flac,
            notwig_ext_core::ExportFormat::Mp3 => notwig_project::ExportFormat::Mp3,
            notwig_ext_core::ExportFormat::Ogg => notwig_project::ExportFormat::Ogg,
        },
        bit_depth: match options.bit_depth {
            notwig_ext_core::ExportBitDepth::Int16 => notwig_project::ExportBitDepth::Int16,
            notwig_ext_core::ExportBitDepth::Int24 => notwig_project::ExportBitDepth::Int24,
            notwig_ext_core::ExportBitDepth::Float32 => notwig_project::ExportBitDepth::Float32,
        },
        dither: options.dither,
        normalize: options.normalize,
    }
}
