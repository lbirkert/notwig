use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use notwig_core::{AssetId, DeviceId, TimeMus, TrackId};
use notwig_ext_core::DeviceMeterSnapshot;

use crate::clipboard::Clipboard;
use crate::waveform::{AudioWaveform, WaveformCache};

pub use notwig_ext_core::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioInputView, AudioSettingsValue, AudioSettingsView, DspAnalysisView,
    ExtensionIndexEntryView, ExtensionInfoView, ExtensionStatusView, MAX_AUDIO_BLOCK_SIZE,
    MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY, MeterValues, PluginEntry, ProjectPickerAction,
    ProjectPickerView, RecentProjectView, RecordingTakeView, RecoveryView,
};

#[derive(Debug, Clone, PartialEq)]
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
    pub open_plugin_editors: BTreeSet<DeviceId>,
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
            open_plugin_editors: BTreeSet::new(),
        }
    }
}

impl RuntimeView {
    pub fn insert_waveform(&mut self, asset_id: AssetId, waveform: AudioWaveform) {
        Arc::make_mut(&mut self.waveforms).insert(asset_id, waveform);
    }
}
