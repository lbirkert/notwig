mod audio;
mod dialogs;
mod extensions;
mod intents;
mod platform;
mod plugin_windows;
mod recording;
mod render;

use crate::clock::{Duration, Instant};
use std::path::PathBuf;
use std::sync::mpsc;

#[cfg(target_arch = "wasm32")]
use crate::audio::AudioService;
#[cfg(not(target_arch = "wasm32"))]
use crate::engine_process::{EngineClient, EngineEvent};
use eframe::egui;
use notwig_core::protocol::CommandPayload;
use notwig_core::{AssetId, DeviceId, TimeMus};
use notwig_ext_core::{
    AppUiState, AudioFilesView, AudioSettingsView, DropAudioTarget, DspAnalysisView, EngineView,
    ExtensionIconsView, ExtensionIndexView, ExtensionsView, MetersView, ProjectRuntimeView,
    RecentProjectView, RecordingTakesView, TransportView, UiIntent,
};

#[cfg(target_arch = "wasm32")]
use crate::web::storage::{ProjectHandle, StorageEvent};
use crate::workspace::Workspace;

use audio::{AUDIO_RESTART_INITIAL_DELAY, AudioImportRequest, MeterSmoother};
use dialogs::DialogAction;
#[cfg(target_arch = "wasm32")]
use platform::WebProjectPicker;
#[cfg(not(target_arch = "wasm32"))]
use platform::platform_pointer;
use platform::{available_audio_options, load_recent_projects};
use recording::{ActiveRecording, append_captures};
use render::RenderJob;
#[cfg(not(target_arch = "wasm32"))]
use render::{RenderEncodeResult, StemsRenderResult};

#[cfg(not(target_arch = "wasm32"))]
pub fn run(initial: Option<PathBuf>) -> Result<(), String> {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../../brand/notwig-app-icon.png"))
            .expect("embedded app icon should be a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Notwig")
            .with_app_id("notwig")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(icon)
            // Let the egui app bar own the title area while keeping the
            // native macOS traffic lights available for window control.
            .with_title_shown(false)
            .with_titlebar_shown(false)
            .with_fullsize_content_view(true)
            .with_drag_and_drop(true),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "Notwig",
        options,
        Box::new(move |cc| {
            notwig_ui::shell_widgets::theme::apply(&cc.egui_ctx);
            notwig_ui::configure_style((*cc.egui_ctx.style()).clone());
            Ok(Box::new(NotwigApp::new(initial)))
        }),
    )
    .map_err(|err| err.to_string())
}

const STARTUP_SPLASH_DURATION: f32 = 1.5;
const STARTUP_SPLASH_FADE_IN: f32 = 0.25;
const STARTUP_SPLASH_FADE_OUT: f32 = 0.8;

struct SplashOpacity {
    content: f32,
    background: f32,
}

struct StartupSplash {
    started: Instant,
}

impl StartupSplash {
    fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }

    fn opacity(&self) -> Option<SplashOpacity> {
        let elapsed = self.started.elapsed().as_secs_f32();
        if elapsed >= STARTUP_SPLASH_DURATION {
            return None;
        }
        let fade_in = (elapsed / STARTUP_SPLASH_FADE_IN).clamp(0.0, 1.0);
        let fade_out =
            ((STARTUP_SPLASH_DURATION - elapsed) / STARTUP_SPLASH_FADE_OUT).clamp(0.0, 1.0);
        Some(SplashOpacity {
            content: fade_in.min(fade_out),
            // Never fade the backdrop in; it follows only the exit fade.
            background: fade_out,
        })
    }
}

pub struct NotwigApp {
    workspace: Workspace,
    startup_splash: StartupSplash,
    ui: AppUiState,
    registry: notwig_core::dsp::DeviceRegistry,
    extensions: crate::extensions::ExtensionManager,
    #[cfg(not(target_arch = "wasm32"))]
    audio: Option<EngineClient>,
    #[cfg(target_arch = "wasm32")]
    audio: Option<AudioService>,
    audio_settings: crate::audio::AudioSettings,
    audio_options: Vec<notwig_ext_core::AudioDriverView>,
    recording: Option<ActiveRecording>,
    fallback_playhead: f64,
    meter_smoother: MeterSmoother,
    last_tick: Instant,
    dialog_rx: Option<mpsc::Receiver<(DialogAction, Option<PathBuf>)>>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pending_drops: Vec<(PathBuf, DropAudioTarget, TimeMus)>,
    #[cfg(not(target_arch = "wasm32"))]
    open_plugin_editors: std::collections::BTreeSet<DeviceId>,
    recovery_error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    recovery_selection: Option<PathBuf>,
    render_job: Option<RenderJob>,
    #[cfg(target_arch = "wasm32")]
    pending_web_encode: Option<RenderJob>,
    #[cfg(not(target_arch = "wasm32"))]
    render_encode_rx: Option<mpsc::Receiver<RenderEncodeResult>>,
    #[cfg(not(target_arch = "wasm32"))]
    stems_render_rx: Option<mpsc::Receiver<StemsRenderResult>>,
    render_playhead: Option<TimeMus>,
    audio_durations: std::collections::BTreeMap<PathBuf, Option<f64>>,
    audio_analysis_pending: std::collections::BTreeSet<PathBuf>,
    audio_analysis_tx: mpsc::Sender<PathBuf>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    audio_analysis_rx: mpsc::Receiver<(PathBuf, Option<f64>)>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    audio_import_tx: mpsc::Sender<AudioImportRequest>,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    audio_import_rx: mpsc::Receiver<(AssetId, Result<notwig_project::ImportedAsset, String>)>,
    engine_crash_reported: bool,
    engine_stopped: bool,
    audio_device_lost: bool,
    audio_device_lost_message: Option<String>,
    next_audio_device_scan: Instant,
    audio_restart_at: Option<Instant>,
    audio_restart_backoff: Duration,
    recent_projects: Vec<RecentProjectView>,
    #[cfg(target_arch = "wasm32")]
    web_project: Option<ProjectHandle>,
    #[cfg(target_arch = "wasm32")]
    web_storage_rx: Option<mpsc::Receiver<StorageEvent>>,
    #[cfg(target_arch = "wasm32")]
    web_picker: Option<WebProjectPicker>,
    #[cfg(target_arch = "wasm32")]
    web_picker_epoch: u64,
}

struct RuntimeSlices {
    transport: TransportView,
    meters: MetersView,
    audio_files: AudioFilesView,
    audio_settings: AudioSettingsView,
    engine: EngineView,
    dsp: DspAnalysisView,
    project: ProjectRuntimeView,
    recording_takes: RecordingTakesView,
    clipboard: notwig_ext_core::Clipboard,
    extensions: ExtensionsView,
    extension_icons: ExtensionIconsView,
    extension_index: ExtensionIndexView,
}

impl NotwigApp {
    #[cfg(not(target_arch = "wasm32"))]
    fn new(initial: Option<PathBuf>) -> Self {
        let opened = match initial.as_deref() {
            Some(path) => Workspace::open(path),
            None => Workspace::new_empty(),
        };
        let mut workspace = match opened {
            Ok(workspace) => workspace,
            Err(err) => {
                let mut workspace = Workspace::new_empty().expect("create fallback workspace");
                workspace.status = Some(format!("Could not open project: {err}"));
                workspace
            }
        };
        if initial.is_none() {
            workspace.load_startup_recovery_candidates();
        }
        let fallback_playhead = workspace.doc.transport.playhead.as_f64();
        let audio_options = available_audio_options();
        let mut audio_settings =
            crate::audio_config::validated(crate::audio_config::load(), &audio_options);
        if audio_settings.block_size == 0 {
            audio_settings.block_size = workspace.audio_block_size;
        }
        let mut rebuild =
            workspace.set_low_latency_monitoring(audio_settings.low_latency_monitoring);
        if workspace.audio_block_size != audio_settings.block_size {
            workspace.audio_block_size = audio_settings.block_size;
            rebuild = true;
        }
        if rebuild {
            workspace.request_engine_rebuild();
        }
        let (audio_import_tx, audio_import_requests) = mpsc::channel::<AudioImportRequest>();
        let (audio_import_results, audio_import_rx) =
            mpsc::channel::<(AssetId, Result<notwig_project::ImportedAsset, String>)>();
        std::thread::spawn(move || {
            while let Ok(request) = audio_import_requests.recv() {
                let result = notwig_project::import_asset(
                    &request.source,
                    &request.target,
                    request.asset_id,
                    request.project_rate,
                )
                .map_err(|err| err.to_string());
                if audio_import_results
                    .send((request.asset_id, result))
                    .is_err()
                {
                    break;
                }
            }
        });
        let (audio_analysis_tx, audio_analysis_requests) = mpsc::channel::<PathBuf>();
        let (audio_analysis_results, audio_analysis_rx) = mpsc::channel::<(PathBuf, Option<f64>)>();
        std::thread::spawn(move || {
            while let Ok(path) = audio_analysis_requests.recv() {
                let duration = notwig_project::probe_audio(&path)
                    .ok()
                    .map(|probe| probe.duration_seconds)
                    .or_else(|| {
                        notwig_project::decode_audio(&path).ok().map(|buffer| {
                            buffer.frame_count() as f64 / f64::from(buffer.sample_rate.max(1))
                        })
                    });
                if audio_analysis_results.send((path, duration)).is_err() {
                    break;
                }
            }
        });
        let extensions = crate::extensions::ExtensionManager::load();
        let mut app = Self {
            workspace,
            startup_splash: StartupSplash::new(),
            ui: AppUiState::default(),
            registry: notwig_core::dsp::stock_registry(),
            extensions,
            audio: None,
            audio_settings,
            audio_options,
            recording: None,
            fallback_playhead,
            meter_smoother: MeterSmoother::default(),
            last_tick: Instant::now(),
            dialog_rx: None,
            pending_drops: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            open_plugin_editors: std::collections::BTreeSet::new(),
            recovery_error: None,
            #[cfg(not(target_arch = "wasm32"))]
            recovery_selection: None,
            render_job: None,
            #[cfg(not(target_arch = "wasm32"))]
            render_encode_rx: None,
            #[cfg(not(target_arch = "wasm32"))]
            stems_render_rx: None,
            render_playhead: None,
            audio_durations: std::collections::BTreeMap::new(),
            audio_analysis_pending: std::collections::BTreeSet::new(),
            audio_analysis_tx,
            audio_analysis_rx,
            audio_import_tx,
            audio_import_rx,
            engine_crash_reported: false,
            engine_stopped: false,
            audio_device_lost: false,
            audio_device_lost_message: None,
            next_audio_device_scan: Instant::now(),
            audio_restart_at: None,
            audio_restart_backoff: AUDIO_RESTART_INITIAL_DELAY,
            recent_projects: load_recent_projects(),
        };
        app.ui.set_shortcuts(crate::shortcuts::load());
        app.sync_extensions();
        app.restart_audio();
        app
    }

    #[cfg(target_arch = "wasm32")]
    pub fn new_web() -> Self {
        let workspace = Workspace::new_empty().expect("create fallback workspace");
        let fallback_playhead = workspace.doc.transport.playhead.as_f64();
        let (audio_import_tx, _audio_import_requests) = mpsc::channel::<AudioImportRequest>();
        let (audio_analysis_tx, _audio_analysis_requests) = mpsc::channel::<PathBuf>();
        let (_audio_analysis_results, audio_analysis_rx) =
            mpsc::channel::<(PathBuf, Option<f64>)>();
        let (_audio_import_results, audio_import_rx) =
            mpsc::channel::<(AssetId, Result<notwig_project::ImportedAsset, String>)>();
        let mut app = Self {
            workspace,
            startup_splash: StartupSplash::new(),
            ui: AppUiState::default(),
            registry: notwig_core::dsp::stock_registry(),
            extensions: crate::extensions::ExtensionManager::load(),
            audio: None,
            audio_settings: crate::audio::AudioSettings {
                block_size: 512,
                low_latency_monitoring: cfg!(not(target_arch = "wasm32")),
                ..crate::audio::AudioSettings::default()
            },
            audio_options: available_audio_options(),
            recording: None,
            fallback_playhead,
            meter_smoother: MeterSmoother::default(),
            last_tick: Instant::now(),
            dialog_rx: None,
            pending_drops: Vec::new(),
            recovery_error: None,
            render_job: None,
            #[cfg(target_arch = "wasm32")]
            pending_web_encode: None,
            render_playhead: None,
            audio_durations: std::collections::BTreeMap::new(),
            audio_analysis_pending: std::collections::BTreeSet::new(),
            audio_analysis_tx,
            audio_analysis_rx,
            audio_import_tx,
            audio_import_rx,
            engine_crash_reported: false,
            engine_stopped: false,
            audio_device_lost: false,
            audio_device_lost_message: None,
            next_audio_device_scan: Instant::now(),
            audio_restart_at: None,
            audio_restart_backoff: AUDIO_RESTART_INITIAL_DELAY,
            recent_projects: load_recent_projects(),
            web_project: None,
            web_storage_rx: None,
            web_picker: None,
            web_picker_epoch: 0,
        };
        app.ui.set_shortcuts(crate::shortcuts::load());
        app.sync_extensions();
        app
    }

    pub fn configure(&mut self, ctx: &egui::Context) {
        notwig_ui::shell_widgets::theme::apply(ctx);
        notwig_ui::configure_style((*ctx.style()).clone());
    }

    pub fn enable_audio(&mut self) {
        self.audio_options = available_audio_options();
        self.restart_audio();
    }

    fn extension_info_view(
        info: &notwig_ext_core::ExtensionInfo,
    ) -> notwig_ext_core::ExtensionInfoView {
        use notwig_ext_core::ExtensionStatus;
        use notwig_ext_core::ExtensionStatusView;

        notwig_ext_core::ExtensionInfoView {
            id: info.id.clone(),
            name: info.name.clone(),
            vendor: info.vendor.clone(),
            version: info.version.clone(),
            description: info.description.clone(),
            image_path: info.image_path.clone(),
            status: match info.status {
                ExtensionStatus::Discovered => ExtensionStatusView::Discovered,
                ExtensionStatus::Loaded => ExtensionStatusView::Loaded,
                ExtensionStatus::Disabled => ExtensionStatusView::Disabled,
                ExtensionStatus::Failed => ExtensionStatusView::Failed,
            },
            enabled: info.enabled,
            device_count: info.device_count,
            targets: info.targets.clone(),
            installed_hash: info.installed_hash.clone(),
            error: info.error.clone(),
        }
    }

    fn extension_index_view(
        entry: &notwig_ext_core::ExtensionIndexEntry,
    ) -> notwig_ext_core::ExtensionIndexEntryView {
        notwig_ext_core::ExtensionIndexEntryView {
            id: entry.id.clone(),
            name: entry.name.clone(),
            vendor: entry.vendor.clone(),
            version: entry.version.clone(),
            urls: entry
                .urls
                .iter()
                .map(|url| notwig_ext_core::ExtensionIndexUrlView {
                    url: url.url.clone(),
                    hash: url.hash.clone(),
                    size: url.size,
                    targets: url.targets.clone(),
                })
                .collect(),
            devices: entry
                .devices
                .iter()
                .map(|device| notwig_ext_core::ExtensionIndexDeviceView {
                    name: device.name.clone(),
                    type_id: device.type_id.clone(),
                })
                .collect(),
            description: entry.description.clone(),
            image: entry.image.clone(),
        }
    }

    fn runtime_slices(&self, snapshot: &crate::audio::AudioSnapshot) -> RuntimeSlices {
        let fallback_time = f64_to_time(self.fallback_playhead);
        let playhead = if let Some(render_playhead) = self.render_playhead {
            render_playhead
        } else if snapshot.running {
            self.interpolated_playhead(snapshot)
        } else {
            fallback_time
        };
        let meters = self.meter_smoother.values().clone();
        let device_meters =
            snapshot.device_meters_for_display(self.workspace.doc.transport.playing);
        let recording_takes = self.recording_take_views(playhead);
        let status = snapshot
            .error
            .clone()
            .or_else(|| self.workspace.status.clone())
            .or_else(|| {
                snapshot.running.then(|| {
                    format!(
                        "Audio: {} · {} Hz · {} ch",
                        snapshot.device_name, snapshot.sample_rate, snapshot.channels
                    )
                })
            });
        let audio_settings = crate::audio::settings_view(
            self.audio_options.clone(),
            &self.audio_settings,
            snapshot.error.clone(),
        );
        #[cfg(target_arch = "wasm32")]
        let project_picker =
            self.web_picker
                .as_ref()
                .map(|picker| notwig_ext_core::ProjectPickerView {
                    epoch: picker.epoch,
                    action: picker.action,
                    projects: picker.projects.clone(),
                    loading: picker.loading,
                    error: picker.error.clone(),
                    suggested_name: picker.suggested_name.clone(),
                });
        #[cfg(not(target_arch = "wasm32"))]
        let project_picker = None;
        RuntimeSlices {
            transport: TransportView {
                playing: self.render_playhead.is_some() || self.workspace.doc.transport.playing,
                playhead,
                play_start: self
                    .workspace
                    .play_start
                    .unwrap_or(self.workspace.doc.transport.playhead),
            },
            meters: MetersView {
                meters,
                device_meters,
            },
            audio_files: AudioFilesView {
                audio_durations: self.audio_durations.clone(),
                audio_analysis_pending: self.audio_analysis_pending.clone(),
            },
            audio_settings,
            engine: EngineView {
                xruns: snapshot.xruns,
                cpu_load: snapshot.cpu_load,
                status,
                engine_crashed: snapshot.crashed,
                engine_stopped: self.engine_stopped,
                audio_device_lost: self.audio_device_lost,
                audio_device_lost_message: self.audio_device_lost_message.clone(),
            },
            dsp: snapshot.dsp.clone(),
            project: ProjectRuntimeView {
                plugins: self.workspace.plugins.clone(),
                bundle_path: self.workspace.bundle.clone(),
                dirty: self.workspace.dirty,
                saving: false,
                recent_projects: self.recent_projects.clone(),
                project_picker,
                #[cfg(not(target_arch = "wasm32"))]
                recovery: self.recovery_view(),
                #[cfg(target_arch = "wasm32")]
                recovery: None,
            },
            recording_takes: RecordingTakesView {
                takes: recording_takes,
            },
            clipboard: self.workspace.clipboard().clone(),
            extensions: ExtensionsView {
                extensions: self
                    .extensions
                    .infos()
                    .iter()
                    .map(Self::extension_info_view)
                    .collect(),
                extensions_error: self.extensions.error().map(str::to_owned),
                extension_errors: self.extensions.errors(),
            },
            extension_icons: ExtensionIconsView {
                icons: self.extensions.icons(),
            },
            extension_index: ExtensionIndexView {
                indexes: self.extensions.indexes(),
                entries: self
                    .extensions
                    .index_entries()
                    .iter()
                    .map(Self::extension_index_view)
                    .collect(),
                errors: self.extensions.index_errors(),
                loading: self.extensions.index_loading(),
                loaded: self.extensions.index_loaded(),
            },
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn recovery_view(&self) -> Option<notwig_ext_core::RecoveryView> {
        if !self.workspace.recovery_offered {
            return None;
        }
        let candidates = self
            .workspace
            .recovery_candidates
            .iter()
            .map(|candidate| notwig_ext_core::RecoveryCandidateView {
                bundle: candidate.bundle.clone(),
                project_name: candidate.project_name.clone(),
                autosave_count: candidate.autosave_count,
            })
            .collect();
        Some(notwig_ext_core::RecoveryView {
            project_name: self.workspace.doc.meta.name.clone(),
            bundle: self.workspace.bundle.clone(),
            error: self.recovery_error.clone(),
            candidates,
            selected: self.effective_recovery_selection(),
        })
    }

    fn advance_fallback(&mut self, playing: bool) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        if playing {
            let bpm = self.workspace.doc.meta.tempo_bpm;
            let beats_per_second = bpm / 60.0;
            self.fallback_playhead += elapsed * beats_per_second;
            if self.workspace.doc.transport.loop_enabled {
                if let Some(range) = self.workspace.doc.transport.loop_range {
                    let start = range.start.as_f64();
                    let end = range.end.as_f64();
                    if end > start {
                        while self.fallback_playhead >= end {
                            self.fallback_playhead -= end - start;
                        }
                    }
                }
            }
        } else {
            self.fallback_playhead = self.workspace.doc.transport.playhead.as_f64();
        }
    }

    fn interpolated_playhead(&self, snapshot: &crate::audio::AudioSnapshot) -> TimeMus {
        if !(snapshot.running && snapshot.playing && self.workspace.doc.transport.playing) {
            return self.workspace.doc.transport.playhead;
        }
        let map = self.workspace.doc.tempo_map();
        let base = snapshot.playhead_samples as f64;
        let elapsed = snapshot
            .playhead_updated
            .map_or(0.0, |updated| updated.elapsed().as_secs_f64());
        let mut samples = base + elapsed * f64::from(snapshot.sample_rate.max(1));
        if self.workspace.doc.transport.loop_enabled
            && let Some(range) = self.workspace.doc.transport.loop_range
        {
            let start = map.mus_to_samples(range.start) as f64;
            let end = map.mus_to_samples(range.end) as f64;
            if end > start && base < end && samples >= end {
                samples = start + (samples - start) % (end - start);
            }
        }
        map.samples_to_mus(samples.max(0.0).round() as u64)
    }

    pub(super) fn current_playhead(&self, snapshot: &crate::audio::AudioSnapshot) -> TimeMus {
        if snapshot.running {
            self.interpolated_playhead(snapshot)
        } else if self.workspace.doc.transport.playing {
            f64_to_time(self.fallback_playhead)
        } else {
            self.workspace.doc.transport.playhead
        }
    }

    pub(super) fn sync_playhead(&mut self) {
        let snapshot = self.audio_snapshot();
        let playhead = self.current_playhead(&snapshot);
        let _ = self.workspace.sync_playhead_for_save(playhead);
        self.fallback_playhead = playhead.as_f64();
    }
}

impl Drop for NotwigApp {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(audio) = &self.audio else {
                return;
            };
            for device_id in self.open_plugin_editors.iter().copied() {
                audio.close_editor(device_id);
            }
            let deadline = Instant::now() + Duration::from_secs(2);
            while Instant::now() < deadline && !self.open_plugin_editors.is_empty() {
                let events = audio.poll();
                for event in events {
                    if let EngineEvent::EditorClosed {
                        device_id,
                        state,
                        error,
                    } = event
                    {
                        self.open_plugin_editors.remove(&device_id);
                        if let Some(error) = error {
                            tracing::warn!(%error, "plugin editor closed with error during shutdown");
                        }
                        if let Some(state) = state {
                            self.workspace.store_plugin_state(device_id, state);
                        }
                    }
                }
                if self.open_plugin_editors.is_empty() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

impl eframe::App for NotwigApp {
    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(target_arch = "wasm32")]
        crate::logging::flush_web();
        self.workspace.poll_engine_build();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.poll_dialog();
            self.poll_audio_analysis();
            self.poll_audio_imports();
        }
        #[cfg(target_arch = "wasm32")]
        self.poll_web_encode();
        self.advance_render();
        #[cfg(target_arch = "wasm32")]
        self.poll_web_recording();
        #[cfg(target_arch = "wasm32")]
        if let Some(error) = self.audio.as_ref().and_then(AudioService::take_input_error) {
            self.notify_error(error);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_render_encode();
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_stems_render();
        #[cfg(target_arch = "wasm32")]
        self.poll_web_storage();
        self.workspace.poll_plugin_catalog();
        self.poll_extension_events(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let events = self
                .audio
                .as_ref()
                .map(EngineClient::poll)
                .unwrap_or_default();
            let mut editor_changes = Vec::new();
            let mut closed_states = Vec::new();
            let mut playback_toggle = false;
            let mut build_results = Vec::new();
            for event in events {
                match event {
                    EngineEvent::BuildFinished(result) => build_results.push(result),
                    EngineEvent::EditorOpened { device_id } => {
                        self.open_plugin_editors.insert(device_id);
                    }
                    EngineEvent::EditorClosed {
                        device_id,
                        state,
                        error,
                    } => {
                        if let Some(error) = error {
                            self.notify_error(error);
                        }
                        self.open_plugin_editors.remove(&device_id);
                        if let Some(state) = state {
                            closed_states.push((device_id, state));
                        }
                    }
                    EngineEvent::EditorParam {
                        device_id,
                        param_id,
                        value,
                    } => editor_changes.push((device_id, param_id, value)),
                    EngineEvent::EditorTransportToggle => playback_toggle = true,
                    EngineEvent::InputError(error) | EngineEvent::Error(error) => {
                        self.notify_error(error);
                    }
                    EngineEvent::RecordingChunk {
                        sample_rate,
                        captures,
                    } => self.append_recording_chunk(sample_rate, captures),
                    EngineEvent::RecordingFinished(captures) => {
                        let end = self
                            .recording
                            .as_ref()
                            .and_then(|active| active.end)
                            .unwrap_or_else(|| {
                                let snapshot = self.audio_snapshot();
                                self.current_playhead(&snapshot)
                            });
                        let Some(mut active) = self.recording.take() else {
                            continue;
                        };
                        let captures = captures
                            .into_iter()
                            .map(|(track_id, buffer)| (track_id, buffer.samples))
                            .collect();
                        append_captures(&mut active, captures);
                        self.finalize_live_recording(active, end);
                        if self.workspace.doc.transport.recording
                            && self.workspace.doc.transport.playing
                            && self.recording.is_none()
                        {
                            self.begin_recording_capture(None);
                        }
                    }
                    EngineEvent::RecordingFailed(error) => {
                        self.recording = None;
                        self.notify_error(error);
                    }
                }
            }
            for result in build_results {
                self.workspace.engine_process_build_finished(result);
            }
            if playback_toggle {
                let intent = if self.workspace.doc.transport.playing {
                    UiIntent::Stop
                } else {
                    UiIntent::Play
                };
                self.handle_intent(intent);
            }
            for (device_id, state) in closed_states {
                self.workspace.set_plugin_state(device_id, state);
            }
            for (device_id, param_id, value) in editor_changes {
                self.ui
                    .editors
                    .last_touched_param
                    .insert(device_id, param_id);
                let result = self.workspace.apply(CommandPayload::SetParam {
                    device_id,
                    param_id,
                    value: notwig_core::ParamValue::F64(value),
                    ramp: None,
                });
                let _ = self.report(result);
            }
        }
        let dialog_open = self.dialog_rx.is_some();
        let rendering = self.render_busy();
        let dirty = if self.workspace.dirty { "*" } else { "" };
        let title = format!("{}{} — Notwig", self.workspace.doc.meta.name, dirty);
        #[cfg(not(target_arch = "wasm32"))]
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        #[cfg(target_arch = "wasm32")]
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            document.set_title(&title);
        }
        let snapshot = self.audio_snapshot();
        #[cfg(not(target_arch = "wasm32"))]
        self.workspace
            .set_engine_playhead_samples(snapshot.playhead_samples);
        self.poll_audio_device_state(&snapshot);
        if snapshot.crashed && !self.engine_crash_reported {
            self.engine_crash_reported = true;
            self.notify_error(
                "Audio engine crashed. Restart the engine to resume playback.".into(),
            );
        } else if !snapshot.crashed {
            self.engine_crash_reported = false;
        }
        let playing = self.workspace.doc.transport.playing;
        if snapshot.running {
            self.last_tick = Instant::now();
            self.fallback_playhead = self
                .workspace
                .doc
                .tempo_map()
                .samples_to_mus(snapshot.playhead_samples)
                .as_f64();
        } else {
            self.advance_fallback(playing);
        }
        if let Some(error) = &snapshot.error {
            if self.workspace.status.as_deref() != Some(error.as_str()) {
                tracing::error!(%error, "engine runtime error");
                self.workspace.status = Some(error.clone());
            }
        }
        self.refresh_recording_waveforms();
        self.meter_smoother.update(
            &snapshot.meters_for_display(self.workspace.doc.transport.playing),
            Instant::now(),
        );
        let slices = self.runtime_slices(&snapshot);
        #[cfg(not(target_arch = "wasm32"))]
        self.ui.shell.set_platform_pointer(platform_pointer(ctx));
        #[cfg(target_arch = "wasm32")]
        self.ui.shell.set_platform_pointer(
            crate::web::take_drag_pointer()
                .or_else(|| ctx.input(|input| input.pointer.latest_pos())),
        );
        self.registry = notwig_core::dsp::stock_registry();
        for spec in self.workspace.plugin_specs() {
            self.registry.register(spec.clone());
        }
        for spec in self.workspace.extension_specs() {
            self.registry.register(spec.clone());
        }
        self.ui.apply_selection(&self.workspace.selection);
        let cx = if let Some(runtime) = self.extensions.runtime() {
            runtime.context()
        } else {
            let table = notwig_ext_core::SharedState::default();
            let calls = notwig_ext_core::LocalRuntimeCalls::with_state(table);
            notwig_ext_core::ExtensionContext::new(0, std::sync::Arc::new(calls), 1)
        };
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppDocumentEp)
                .set(self.workspace.doc.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppTransportEp)
                .set(slices.transport),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppMetersEp)
                .set(slices.meters.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppAudioFilesEp)
                .set(slices.audio_files.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppAudioSettingsEp)
                .set(slices.audio_settings.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppEngineEp)
                .set(slices.engine.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppDspEp)
                .set(slices.dsp.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppProjectEp)
                .set(slices.project.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppRecordingTakesEp)
                .set(slices.recording_takes.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppClipboardEp)
                .set(slices.clipboard.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppExtensionsEp)
                .set(slices.extensions.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppExtensionIconsEp)
                .set(slices.extension_icons.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppExtensionIndexEp)
                .set(slices.extension_index.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppDeviceRegistryEp)
                .set(self.registry.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppShellEp)
                .set(self.ui.shell.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppTimelineEp)
                .set(self.ui.timeline.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppEditorEp)
                .set(self.ui.editors.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppCommandEp)
                .set(self.ui.commands.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppSettingsEp)
                .set(self.ui.settings.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppRenderEp)
                .set(self.ui.render.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppProjectPickerEp)
                .set(self.ui.project_picker.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppAnalyzerEp)
                .set(self.ui.analyzer.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppDebugEp)
                .set(self.ui.debug.clone()),
        );
        let _ = notwig_ext_core::block_on(
            cx.extension(notwig_ext_core::AppWaveformsEp)
                .set((*self.workspace.waveforms).clone()),
        );
        let mut ui_host = teilbar_ui::UiHost::new(ctx.clone());
        for (key, dark_mode) in [
            (notwig_ui::shell_widgets::brand::DARK_TEXTURE, true),
            (notwig_ui::shell_widgets::brand::LIGHT_TEXTURE, false),
        ] {
            if !ui_host.has_texture(key) {
                ui_host.register_texture(key, notwig_ui::shell_widgets::brand::image(dark_mode));
            }
        }
        let frame = {
            let rect = ctx.screen_rect();
            ui_host.show(ctx, rect, |builder| {
                // Teilbar's host installs its own default assets at the start
                // of `show`; reinstall Notwig's fonts (including Lucide)
                // before any pane is built.
                notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
                match notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppEp).draw(builder))
                {
                    Ok(builder) => builder,
                    Err(_) => teilbar_ui::UiBuilder::new(rect, teilbar_ui::UiInput::default()),
                }
            })
        };
        if let Ok(shell) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppShellEp).get())
        {
            self.ui.shell = shell;
        }
        if let Ok(timeline) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppTimelineEp).get())
        {
            self.ui.timeline = timeline;
        }
        if let Ok(editors) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppEditorEp).get())
        {
            self.ui.editors = editors;
        }
        if let Ok(commands) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppCommandEp).get())
        {
            self.ui.commands = commands;
        }
        if let Ok(settings) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppSettingsEp).get())
        {
            self.ui.settings = settings;
        }
        if let Ok(render) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppRenderEp).get())
        {
            self.ui.render = render;
        }
        if let Ok(project_picker) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppProjectPickerEp).get())
        {
            self.ui.project_picker = project_picker;
        }
        if let Ok(analyzer) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppAnalyzerEp).get())
        {
            self.ui.analyzer = analyzer;
        }
        if let Ok(debug) =
            notwig_ext_core::block_on(cx.extension(notwig_ext_core::AppDebugEp).get())
        {
            self.ui.debug = debug;
        }
        let actions = frame.actions;
        let mut intents = std::mem::take(&mut self.ui.shell.intents);
        let _ = frame.leaves;
        for action in actions {
            if let Some(command_id) = action.id.strip_prefix("command:") {
                let context = notwig_ext_core::command_context(
                    &self.ui,
                    &self.workspace.doc,
                    &slices.transport,
                    &slices.dsp,
                );
                intents.push(UiIntent::RunExtensionCommand {
                    command_id: command_id.to_owned(),
                    context,
                });
            } else {
                match action.id.as_str() {
                    "play" => intents.push(UiIntent::Play),
                    "pause" => intents.push(UiIntent::Pause),
                    "stop" => intents.push(UiIntent::Stop),
                    "toggle-loop" => intents.push(UiIntent::ToggleLoop),
                    "toggle-metronome" => intents.push(UiIntent::ToggleMetronome),
                    "quit" => intents.push(UiIntent::Quit),
                    _ => {}
                }
            }
        }
        let mut selection_restored = false;
        for intent in intents {
            selection_restored |= matches!(&intent, UiIntent::Undo | UiIntent::Redo);
            if matches!(intent, UiIntent::Quit) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.handle_intent(intent);
            }
        }
        if selection_restored {
            self.ui.apply_selection(&self.workspace.selection);
        } else {
            let mut selection = self.ui.project_selection(&self.workspace.doc);
            if selection.editor.is_none()
                && self.ui.editors.clip_editor.is_none()
                && self.ui.editors.midi_editor.is_none()
                && self.ui.editors.automation_editor.is_none()
            {
                selection
                    .editor
                    .clone_from(&self.workspace.selection.editor);
            }
            self.workspace.set_selection(selection);
        }
        if let Some(opacity) = self.startup_splash.opacity() {
            notwig_ui::shell_widgets::splash::show_startup_splash(
                ctx,
                opacity.content,
                opacity.background,
            );
            ctx.request_repaint();
        }
        if self.ui.take_shortcuts_dirty() {
            let result = crate::shortcuts::save(self.ui.commands.shortcuts());
            let _ = self.report(result);
        }
        self.workspace.autosave_if_due();
        if dialog_open || self.ui.debug.viewer_open {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if rendering {
            // An active render advances only when `update` runs, so drive it
            // continuously instead of following the idle repaint cadence.
            ctx.request_repaint();
        } else if playing {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else if snapshot.running {
            ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.workspace.engine_building() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.workspace.end_session();
        if let Err(err) = crate::audio_config::save(&self.audio_settings) {
            tracing::warn!(error = %err, "could not save audio settings on exit");
        }
    }
}

fn f64_to_time(value: f64) -> TimeMus {
    TimeMus::new((value.max(0.0) * 1_000_000.0).round() as i64, 1_000_000)
}
