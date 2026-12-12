use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use notwig_core::{AssetId, DeviceId, DeviceKind, TimeMus, TrackId};
use notwig_ext_core::DeviceMeterSnapshot;
use notwig_ext_core::extensions::target::{is_supported, is_wasm};

use crate::shell::clipboard::Clipboard;
use notwig_ui::waveform::{AudioWaveform, WaveformCache};

pub const MAX_AUDIO_BLOCK_SIZE: u32 = 8192;
pub const MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY: u32 = 2048;

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MeterValues {
    pub peak_l: f32,
    pub peak_r: f32,
    pub rms_l: f32,
    pub rms_r: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PluginEntry {
    pub type_id: String,
    pub name: String,
    pub vendor: String,
    pub is_instrument: bool,
    pub kind: DeviceKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AudioChannelDirection {
    #[default]
    Input,
    Output,
}

impl AudioChannelDirection {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Input => "Input",
            Self::Output => "Output",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AudioChannelFormat {
    #[default]
    Mono,
    Stereo,
}

impl AudioChannelFormat {
    #[must_use]
    pub fn channel_count(self) -> u16 {
        match self {
            Self::Mono => 1,
            Self::Stereo => 2,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Mono => "Mono",
            Self::Stereo => "Stereo",
        }
    }
}

/// UI-owned extension lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ExtensionStatusView {
    Discovered,
    Loaded,
    Disabled,
    Failed,
}

/// UI-owned installed extension summary.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionInfoView {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub description: Option<String>,
    pub image_path: Option<PathBuf>,
    pub status: ExtensionStatusView,
    pub enabled: bool,
    pub device_count: usize,
    pub targets: Vec<String>,
    pub installed_hash: Option<String>,
    pub error: Option<String>,
}

/// UI-owned index download entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionIndexUrlView {
    pub url: String,
    pub hash: String,
    pub size: u64,
    pub targets: Vec<String>,
}

/// UI-owned index device entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionIndexDeviceView {
    pub name: String,
    pub type_id: String,
}

/// UI-owned extension index entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionIndexEntryView {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub urls: Vec<ExtensionIndexUrlView>,
    pub devices: Vec<ExtensionIndexDeviceView>,
    pub description: Option<String>,
    pub image: Option<String>,
}

/// A user-named input or output mapped to physical channels on an audio device.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioChannelConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub direction: AudioChannelDirection,
    #[serde(default)]
    pub format: AudioChannelFormat,
    #[serde(default)]
    pub driver: String,
    #[serde(default)]
    pub device: String,
    #[serde(default, alias = "first_channel")]
    pub left_channel: u16,
    #[serde(default)]
    pub right_channel: Option<u16>,
}

impl AudioChannelConfig {
    #[must_use]
    pub fn channel_count(&self) -> u16 {
        self.format.channel_count()
    }

    #[must_use]
    pub fn resolved_right_channel(&self) -> Option<u16> {
        (self.channel_count() >= 2).then(|| {
            self.right_channel
                .unwrap_or_else(|| self.left_channel.saturating_add(1))
        })
    }

    #[must_use]
    pub fn kind_label(&self) -> String {
        format!("{} {}", self.format.label(), self.direction.label())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioSettingsValue {
    pub driver: String,
    pub device: String,
    pub sample_rate: String,
    pub block_size: u32,
    pub low_latency_block_size: u32,
    pub low_latency_monitoring: bool,
    pub channels: Vec<AudioChannelConfig>,
    pub master_output: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AudioInputView {
    pub driver: String,
    pub device: String,
    pub label: String,
    pub channels: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioDeviceView {
    pub id: String,
    pub label: String,
    pub input_channels: u16,
    pub output_channels: u16,
    pub sample_rates: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioDriverView {
    pub id: String,
    pub label: String,
    pub devices: Vec<AudioDeviceView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct AudioSettingsView {
    pub drivers: Vec<AudioDriverView>,
    pub current: AudioSettingsValue,
    pub error: Option<String>,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RecordingTakeView {
    pub track_id: TrackId,
    pub start: TimeMus,
    pub end: TimeMus,
    pub waveform: Arc<AudioWaveform>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DspAnalysisView {
    pub history: Vec<f32>,
    pub block_size: u32,
    pub sample_rate: u32,
    pub deadline_ms: f32,
    pub load_avg_ms: f32,
    pub load_max_ms: f32,
    pub period_jitter_percent: f32,
    pub input_latency_samples: u64,
    pub output_latency_samples: u64,
    pub timing: String,
}

impl Default for DspAnalysisView {
    fn default() -> Self {
        Self {
            history: Vec::new(),
            block_size: 512,
            sample_rate: 48_000,
            deadline_ms: 512.0 / 48_000.0 * 1000.0,
            load_avg_ms: 0.0,
            load_max_ms: 0.0,
            period_jitter_percent: 0.0,
            input_latency_samples: 0,
            output_latency_samples: 0,
            timing: "Device".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecentProjectView {
    pub label: String,
    pub key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ProjectPickerAction {
    Open,
    SaveAs,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectPickerView {
    pub epoch: u64,
    pub action: ProjectPickerAction,
    pub projects: Vec<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub suggested_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecoveryCandidateView {
    pub bundle: PathBuf,
    pub project_name: String,
    pub autosave_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecoveryView {
    pub project_name: String,
    pub bundle: Option<PathBuf>,
    pub error: Option<String>,
    pub candidates: Vec<RecoveryCandidateView>,
    pub selected: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RuntimeView {
    pub playing: bool,
    pub playhead: TimeMus,
    pub play_start: TimeMus,
    pub meters: BTreeMap<TrackId, MeterValues>,
    pub device_meters: BTreeMap<DeviceId, DeviceMeterSnapshot>,
    pub waveforms: Arc<WaveformCache>,
    pub audio_durations: BTreeMap<PathBuf, Option<f64>>,
    pub audio_analysis_pending: BTreeSet<PathBuf>,
    pub xruns: u64,
    pub cpu_load: Option<f32>,
    pub status: Option<String>,
    pub engine_crashed: bool,
    pub engine_stopped: bool,
    pub audio_device_lost: bool,
    pub audio_device_lost_message: Option<String>,
    pub plugins: Vec<PluginEntry>,
    pub bundle_path: Option<PathBuf>,
    pub dirty: bool,
    pub saving: bool,
    pub audio_settings: AudioSettingsView,
    pub recording_takes: Vec<RecordingTakeView>,
    pub dsp: DspAnalysisView,
    pub clipboard: Clipboard,
    pub extensions: Vec<ExtensionInfoView>,
    pub extensions_error: Option<String>,
    pub extension_errors: Vec<String>,
    pub extension_icons: BTreeMap<String, Arc<Vec<u8>>>,
    pub extension_indexes: Vec<String>,
    pub extension_index: Vec<ExtensionIndexEntryView>,
    pub extension_index_errors: Vec<String>,
    pub extension_index_loading: bool,
    pub extension_index_loaded: bool,
    pub recent_projects: Vec<RecentProjectView>,
    pub project_picker: Option<ProjectPickerView>,
    pub recovery: Option<RecoveryView>,
}

impl Default for RuntimeView {
    fn default() -> Self {
        Self {
            playing: false,
            playhead: TimeMus::zero(),
            play_start: TimeMus::zero(),
            meters: BTreeMap::new(),
            device_meters: BTreeMap::new(),
            waveforms: Arc::default(),
            audio_durations: BTreeMap::new(),
            audio_analysis_pending: BTreeSet::new(),
            xruns: 0,
            cpu_load: None,
            status: None,
            engine_crashed: false,
            engine_stopped: false,
            audio_device_lost: false,
            audio_device_lost_message: None,
            plugins: Vec::new(),
            bundle_path: None,
            dirty: false,
            saving: false,
            audio_settings: AudioSettingsView::default(),
            recording_takes: Vec::new(),
            dsp: DspAnalysisView::default(),
            clipboard: Clipboard::default(),
            extensions: Vec::new(),
            extensions_error: None,
            extension_errors: Vec::new(),
            extension_icons: BTreeMap::new(),
            extension_indexes: Vec::new(),
            extension_index: Vec::new(),
            extension_index_errors: Vec::new(),
            extension_index_loading: false,
            extension_index_loaded: false,
            recent_projects: Vec::new(),
            project_picker: None,
            recovery: None,
        }
    }
}

impl RuntimeView {
    pub fn insert_waveform(&mut self, asset_id: AssetId, waveform: AudioWaveform) {
        Arc::make_mut(&mut self.waveforms).insert(asset_id, waveform);
    }
}

impl ExtensionIndexEntryView {
    /// Returns the first download containing a supported target.
    #[must_use]
    pub fn download_for_host(&self) -> Option<&ExtensionIndexUrlView> {
        self.urls
            .iter()
            .find(|download| download.targets.iter().any(|target| is_supported(target)))
    }

    /// Returns the first download containing the Wasm target.
    #[must_use]
    pub fn download_for_wasm(&self) -> Option<&ExtensionIndexUrlView> {
        self.urls
            .iter()
            .find(|download| download.targets.iter().any(|target| is_wasm(target)))
    }
}
