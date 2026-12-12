use notwig_core::TrackId;
use teilbar::prelude::*;

use crate::clipboard::Clipboard;
use notwig_ui::shell_widgets::SnapSettings;

mod automation;
mod notifications;
mod runtime;
mod viewport;

pub(crate) use automation::AutomationDrag;
pub use automation::AutomationEditorState;
pub use notifications::{Notification, NotificationKind};
pub use notwig_core::selection::{ArrangerSelection as Selection, SelectionGroup, TimeSelection};
pub use runtime::{
    AudioChannelConfig, AudioChannelDirection, AudioChannelFormat, AudioDeviceView,
    AudioDriverView, AudioFilesView, AudioInputView, AudioSettingsValue, AudioSettingsView,
    DspAnalysisView, EngineView, ExtensionIconsView, ExtensionIndexDeviceView,
    ExtensionIndexEntryView, ExtensionIndexUrlView, ExtensionIndexView, ExtensionInfoView,
    ExtensionStatusView, ExtensionsView, MAX_AUDIO_BLOCK_SIZE,
    MAX_AUDIO_BLOCK_SIZE_WITHOUT_LOW_LATENCY, MeterValues, MetersView, PluginEntry,
    ProjectPickerAction, ProjectPickerView, ProjectRuntimeView, RecentProjectView,
    RecordingTakeView, RecordingTakesView, RecoveryCandidateView, RecoveryView, TransportView,
};
pub use viewport::Viewport;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EditFocus {
    #[default]
    Timeline,
    ClipEditor,
    MidiEditor,
    AutomationEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OpenedEditor {
    DeviceEditor,
    ClipEditor,
    MidiEditor,
    AutomationEditor,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UiState {
    pub selection: Selection,
    pub viewport: Viewport,
    pub snap: SnapSettings,
    pub notifications: Vec<Notification>,
    pub peak_hold: std::collections::BTreeMap<TrackId, f32>,
    /// Last timestamp passed to [`UiState::expire_notifications`]. Notifications
    /// created with [`UiState::notify`] use it as `created_at`, so the caller
    /// only has to provide a clock when expiring.
    clock: f64,
}

impl UiState {
    /// Records a block peak and returns the held maximum since the last reset.
    pub fn record_peak(&mut self, track_id: TrackId, peak: f32) -> f32 {
        let held = self.peak_hold.entry(track_id).or_insert(0.0);
        *held = held.max(peak.max(0.0));
        *held
    }

    pub fn reset_peak(&mut self, track_id: TrackId) {
        self.peak_hold.remove(&track_id);
    }
}

/// Extension point for the project document slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppDocumentExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<ProjectDoc, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, doc: ProjectDoc) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppDocumentExtension, count = 1)]
pub struct AppDocumentEp;

/// Extension point for the transport projection slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppTransportExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<TransportView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        transport: TransportView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppTransportExtension, count = 1)]
pub struct AppTransportEp;

/// Extension point for the metering slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppMetersExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<MetersView, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, meters: MetersView) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppMetersExtension, count = 1)]
pub struct AppMetersEp;

/// Extension point for audio file analysis state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppAudioFilesExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AudioFilesView, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, files: AudioFilesView)
    -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppAudioFilesExtension, count = 1)]
pub struct AppAudioFilesEp;

/// Extension point for audio settings state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppAudioSettingsExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AudioSettingsView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        settings: AudioSettingsView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppAudioSettingsExtension, count = 1)]
pub struct AppAudioSettingsEp;

/// Extension point for engine status state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppEngineExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<EngineView, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, engine: EngineView) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppEngineExtension, count = 1)]
pub struct AppEngineEp;

/// Extension point for DSP analysis state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppDspExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<DspAnalysisView, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, dsp: DspAnalysisView) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppDspExtension, count = 1)]
pub struct AppDspEp;

/// Extension point for project-level runtime state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppProjectExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<ProjectRuntimeView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        project: ProjectRuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppProjectExtension, count = 1)]
pub struct AppProjectEp;

/// Extension point for live recording preview takes.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppRecordingTakesExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<RecordingTakesView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        takes: RecordingTakesView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppRecordingTakesExtension, count = 1)]
pub struct AppRecordingTakesEp;

/// Extension point for clipboard contents.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppClipboardExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<Clipboard, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, clipboard: Clipboard) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppClipboardExtension, count = 1)]
pub struct AppClipboardEp;

/// Extension point for installed extension metadata.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppExtensionsExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<ExtensionsView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        extensions: ExtensionsView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppExtensionsExtension, count = 1)]
pub struct AppExtensionsEp;

/// Extension point for installed extension icons.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppExtensionIconsExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<ExtensionIconsView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        icons: ExtensionIconsView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppExtensionIconsExtension, count = 1)]
pub struct AppExtensionIconsEp;

/// Extension point for extension index state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppExtensionIndexExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<ExtensionIndexView, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        index: ExtensionIndexView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppExtensionIndexExtension, count = 1)]
pub struct AppExtensionIndexEp;

/// Extension point for the device catalog slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppDeviceRegistryExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<DeviceRegistry, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        registry: DeviceRegistry,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppDeviceRegistryExtension, count = 1)]
pub struct AppDeviceRegistryEp;

/// Extension point for the UI and session state slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppUiStateExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppUiState, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppUiState) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppUiStateExtension, count = 1)]
pub struct AppUiStateEp;

/// Extension point for the derived waveform cache slice.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppWaveformsExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<WaveformCache, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        waveforms: WaveformCache,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppWaveformsExtension, count = 1)]
pub struct AppWaveformsEp;

#[derive(Clone)]
pub struct CoreAppDocumentState {
    data: std::sync::Arc<std::sync::Mutex<ProjectDoc>>,
}

impl Default for CoreAppDocumentState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(default_project_doc())),
        }
    }
}

impl AppDocumentExtension for CoreAppDocumentState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<ProjectDoc, ExtensionError> {
        self.data
            .lock()
            .map(|doc| doc.clone())
            .map_err(|_| ExtensionError::new("application document state lock poisoned"))
    }

    async fn set(&self, _cx: &ExtensionContext, doc: ProjectDoc) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application document state lock poisoned"))? = doc;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppTransportState {
    data: std::sync::Arc<std::sync::Mutex<TransportView>>,
}

impl Default for CoreAppTransportState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(TransportView::default())),
        }
    }
}

impl AppTransportExtension for CoreAppTransportState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<TransportView, ExtensionError> {
        self.data
            .lock()
            .map(|transport| *transport)
            .map_err(|_| ExtensionError::new("application transport state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        transport: TransportView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application transport state lock poisoned"))? =
            transport;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppMetersState {
    data: std::sync::Arc<std::sync::Mutex<MetersView>>,
}

impl Default for CoreAppMetersState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(MetersView::default())),
        }
    }
}

impl AppMetersExtension for CoreAppMetersState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<MetersView, ExtensionError> {
        self.data
            .lock()
            .map(|meters| meters.clone())
            .map_err(|_| ExtensionError::new("application meters state lock poisoned"))
    }

    async fn set(&self, _cx: &ExtensionContext, meters: MetersView) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application meters state lock poisoned"))? = meters;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppAudioFilesState {
    data: std::sync::Arc<std::sync::Mutex<AudioFilesView>>,
}

impl Default for CoreAppAudioFilesState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AudioFilesView::default())),
        }
    }
}

impl AppAudioFilesExtension for CoreAppAudioFilesState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AudioFilesView, ExtensionError> {
        self.data
            .lock()
            .map(|files| files.clone())
            .map_err(|_| ExtensionError::new("application audio files state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        files: AudioFilesView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application audio files state lock poisoned"))? =
            files;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppAudioSettingsState {
    data: std::sync::Arc<std::sync::Mutex<AudioSettingsView>>,
}

impl Default for CoreAppAudioSettingsState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AudioSettingsView::default())),
        }
    }
}

impl AppAudioSettingsExtension for CoreAppAudioSettingsState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AudioSettingsView, ExtensionError> {
        self.data
            .lock()
            .map(|settings| settings.clone())
            .map_err(|_| ExtensionError::new("application audio settings state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        settings: AudioSettingsView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application audio settings state lock poisoned"))? =
            settings;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppEngineState {
    data: std::sync::Arc<std::sync::Mutex<EngineView>>,
}

impl Default for CoreAppEngineState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(EngineView::default())),
        }
    }
}

impl AppEngineExtension for CoreAppEngineState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<EngineView, ExtensionError> {
        self.data
            .lock()
            .map(|engine| engine.clone())
            .map_err(|_| ExtensionError::new("application engine state lock poisoned"))
    }

    async fn set(&self, _cx: &ExtensionContext, engine: EngineView) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application engine state lock poisoned"))? = engine;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppDspState {
    data: std::sync::Arc<std::sync::Mutex<DspAnalysisView>>,
}

impl Default for CoreAppDspState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(DspAnalysisView::default())),
        }
    }
}

impl AppDspExtension for CoreAppDspState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<DspAnalysisView, ExtensionError> {
        self.data
            .lock()
            .map(|dsp| dsp.clone())
            .map_err(|_| ExtensionError::new("application DSP state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        dsp: DspAnalysisView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application DSP state lock poisoned"))? = dsp;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppProjectState {
    data: std::sync::Arc<std::sync::Mutex<ProjectRuntimeView>>,
}

impl Default for CoreAppProjectState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(ProjectRuntimeView::default())),
        }
    }
}

impl AppProjectExtension for CoreAppProjectState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<ProjectRuntimeView, ExtensionError> {
        self.data
            .lock()
            .map(|project| project.clone())
            .map_err(|_| ExtensionError::new("application project state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        project: ProjectRuntimeView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application project state lock poisoned"))? = project;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppRecordingTakesState {
    data: std::sync::Arc<std::sync::Mutex<RecordingTakesView>>,
}

impl Default for CoreAppRecordingTakesState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(RecordingTakesView::default())),
        }
    }
}

impl AppRecordingTakesExtension for CoreAppRecordingTakesState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<RecordingTakesView, ExtensionError> {
        self.data
            .lock()
            .map(|takes| takes.clone())
            .map_err(|_| ExtensionError::new("application recording takes state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        takes: RecordingTakesView,
    ) -> Result<(), ExtensionError> {
        *self.data.lock().map_err(|_| {
            ExtensionError::new("application recording takes state lock poisoned")
        })? = takes;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppClipboardState {
    data: std::sync::Arc<std::sync::Mutex<Clipboard>>,
}

impl Default for CoreAppClipboardState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(Clipboard::default())),
        }
    }
}

impl AppClipboardExtension for CoreAppClipboardState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<Clipboard, ExtensionError> {
        self.data
            .lock()
            .map(|clipboard| clipboard.clone())
            .map_err(|_| ExtensionError::new("application clipboard state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        clipboard: Clipboard,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application clipboard state lock poisoned"))? =
            clipboard;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppExtensionsState {
    data: std::sync::Arc<std::sync::Mutex<ExtensionsView>>,
}

impl Default for CoreAppExtensionsState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(ExtensionsView::default())),
        }
    }
}

impl AppExtensionsExtension for CoreAppExtensionsState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<ExtensionsView, ExtensionError> {
        self.data
            .lock()
            .map(|extensions| extensions.clone())
            .map_err(|_| ExtensionError::new("application extensions state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        extensions: ExtensionsView,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application extensions state lock poisoned"))? =
            extensions;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppExtensionIconsState {
    data: std::sync::Arc<std::sync::Mutex<ExtensionIconsView>>,
}

impl Default for CoreAppExtensionIconsState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(ExtensionIconsView::default())),
        }
    }
}

impl AppExtensionIconsExtension for CoreAppExtensionIconsState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<ExtensionIconsView, ExtensionError> {
        self.data
            .lock()
            .map(|icons| icons.clone())
            .map_err(|_| ExtensionError::new("application extension icons state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        icons: ExtensionIconsView,
    ) -> Result<(), ExtensionError> {
        *self.data.lock().map_err(|_| {
            ExtensionError::new("application extension icons state lock poisoned")
        })? = icons;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppExtensionIndexState {
    data: std::sync::Arc<std::sync::Mutex<ExtensionIndexView>>,
}

impl Default for CoreAppExtensionIndexState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(ExtensionIndexView::default())),
        }
    }
}

impl AppExtensionIndexExtension for CoreAppExtensionIndexState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<ExtensionIndexView, ExtensionError> {
        self.data
            .lock()
            .map(|index| index.clone())
            .map_err(|_| ExtensionError::new("application extension index state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        index: ExtensionIndexView,
    ) -> Result<(), ExtensionError> {
        *self.data.lock().map_err(|_| {
            ExtensionError::new("application extension index state lock poisoned")
        })? = index;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppDeviceRegistryState {
    data: std::sync::Arc<std::sync::Mutex<DeviceRegistry>>,
}

impl Default for CoreAppDeviceRegistryState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(notwig_core::dsp::stock_registry())),
        }
    }
}

impl AppDeviceRegistryExtension for CoreAppDeviceRegistryState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<DeviceRegistry, ExtensionError> {
        self.data
            .lock()
            .map(|registry| registry.clone())
            .map_err(|_| ExtensionError::new("application device registry lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        registry: DeviceRegistry,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application device registry lock poisoned"))? =
            registry;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppUiState {
    data: std::sync::Arc<std::sync::Mutex<AppUiState>>,
}

impl Default for CoreAppUiState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppUiState::default())),
        }
    }
}

impl AppUiStateExtension for CoreAppUiState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppUiState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application UI state lock poisoned"))
    }

    async fn set(&self, _cx: &ExtensionContext, state: AppUiState) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application UI state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppWaveforms {
    data: std::sync::Arc<std::sync::Mutex<WaveformCache>>,
}

impl Default for CoreAppWaveforms {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(WaveformCache::default())),
        }
    }
}

impl AppWaveformsExtension for CoreAppWaveforms {
    async fn get(&self, _cx: &ExtensionContext) -> Result<WaveformCache, ExtensionError> {
        self.data
            .lock()
            .map(|waveforms| waveforms.clone())
            .map_err(|_| ExtensionError::new("application waveform cache lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        waveforms: WaveformCache,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application waveform cache lock poisoned"))? =
            waveforms;
        Ok(())
    }
}

pub fn load(pack: &mut ::teilbar::prelude::ExtensionPack) {
    pack.defines(AppDocumentEp);
    pack.adds(AppDocumentEp, CoreAppDocumentState::default);
    pack.defines(AppTransportEp);
    pack.adds(AppTransportEp, CoreAppTransportState::default);
    pack.defines(AppMetersEp);
    pack.adds(AppMetersEp, CoreAppMetersState::default);
    pack.defines(AppAudioFilesEp);
    pack.adds(AppAudioFilesEp, CoreAppAudioFilesState::default);
    pack.defines(AppAudioSettingsEp);
    pack.adds(AppAudioSettingsEp, CoreAppAudioSettingsState::default);
    pack.defines(AppEngineEp);
    pack.adds(AppEngineEp, CoreAppEngineState::default);
    pack.defines(AppDspEp);
    pack.adds(AppDspEp, CoreAppDspState::default);
    pack.defines(AppProjectEp);
    pack.adds(AppProjectEp, CoreAppProjectState::default);
    pack.defines(AppRecordingTakesEp);
    pack.adds(AppRecordingTakesEp, CoreAppRecordingTakesState::default);
    pack.defines(AppClipboardEp);
    pack.adds(AppClipboardEp, CoreAppClipboardState::default);
    pack.defines(AppExtensionsEp);
    pack.adds(AppExtensionsEp, CoreAppExtensionsState::default);
    pack.defines(AppExtensionIconsEp);
    pack.adds(AppExtensionIconsEp, CoreAppExtensionIconsState::default);
    pack.defines(AppExtensionIndexEp);
    pack.adds(AppExtensionIndexEp, CoreAppExtensionIndexState::default);
    pack.defines(AppDeviceRegistryEp);
    pack.adds(AppDeviceRegistryEp, CoreAppDeviceRegistryState::default);
    pack.defines(AppUiStateEp);
    pack.adds(AppUiStateEp, CoreAppUiState::default);
    pack.defines(AppWaveformsEp);
    pack.adds(AppWaveformsEp, CoreAppWaveforms::default);
}
use std::collections::{BTreeMap, BTreeSet};

use egui::Rect;
use notwig_core::ProjectDoc;
use notwig_core::dsp::DeviceRegistry;

use crate::audio_editor::ClipEditorState;
use crate::device_editor::DeviceBrowserState;
use crate::midi_editor::MidiEditorState;
use crate::shell::commands::Shortcuts;
use crate::shell::drop_target::DragPreview;
use crate::shell::intent::UiIntent;
// The UI state uses the runtime view types re-exported from this module.
use notwig_ui::waveform::WaveformCache;

/// Host-owned UI state shared by the extension regions.
///
/// This is state, not a drawing entrypoint: the app draws only through
/// `AppExtension::draw`, and regions read or mutate this container while
/// building their `UiBuilder` trees.
/// In-progress device drag in the device-editor chain.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct DeviceDragState {
    pub(crate) device_id: notwig_core::DeviceId,
    pub(crate) chain_id: notwig_core::DeviceChainId,
    pub(crate) origin: usize,
    pub(crate) target: usize,
    pub(crate) cards: Vec<(notwig_core::DeviceId, Rect)>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AppUiState {
    pub state: UiState,
    pub intents: Vec<UiIntent>,
    pub(crate) extension_bottom_panel: Option<String>,
    pub(crate) extension_panel_keyboard: bool,
    pub(crate) extension_audio_sub_editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
    pub show_notifications: bool,
    pub show_help: bool,
    pub(crate) combo_states: BTreeMap<String, (usize, bool)>,
    pub track_rows: BTreeMap<TrackId, Rect>,
    pub last_track_rows: BTreeMap<TrackId, Rect>,
    pub collapsed_tracks: BTreeSet<TrackId>,
    pub timeline_width: f32,
    pub timeline_left: f32,
    pub arranger_header_width: f32,
    pub arranger_rect: Rect,
    pub last_pointer: Option<egui::Pos2>,
    pub loop_drag_start: Option<notwig_core::TimeMus>,
    pub drag_preview: Option<DragPreview>,
    pub clip_editor: Option<ClipEditorState>,
    pub clip_editor_content_rect: Rect,
    pub midi_editor: Option<MidiEditorState>,
    pub automation_editor: Option<AutomationEditorState>,
    pub automation_visible_tracks: BTreeSet<TrackId>,
    pub(crate) device_drag: Option<DeviceDragState>,
    pub midi_editor_content_rect: Rect,
    pub edit_focus: EditFocus,
    pub last_touched_param: BTreeMap<notwig_core::DeviceId, notwig_core::ParamId>,
    pub device_param_search: String,
    pub device_param_scroll: f32,
    pub device_browser: Option<DeviceBrowserState>,
    pub show_info: bool,
    pub currently_opened: Option<OpenedEditor>,
    pub settings_open: bool,
    pub settings_category: crate::settings::SettingsCategory,
    pub audio_draft: AudioSettingsValue,
    pub(crate) shortcuts: Shortcuts,
    pub(crate) commands: Vec<notwig_ext_core::CommandDescriptor>,
    pub(crate) command_palette: Option<crate::command_palette_drawer::CommandPaletteState>,
    pub(crate) pending_builtin_command: Option<crate::shell::commands::ShortcutCommand>,
    pub(crate) shortcut_editor: crate::shell::commands::ShortcutEditorState,
    pub dsp_open: bool,
    pub render_open: bool,
    pub render_start: notwig_core::TimeMus,
    pub render_end: notwig_core::TimeMus,
    pub render_options: crate::shell::intent::ExportOptions,
    pub render_progress: Option<f32>,
    pub(crate) project_picker_epoch: u64,
    pub(crate) project_picker_name: String,
    pub(crate) project_picker_confirm_overwrite: bool,
    pub(crate) extension_index_input: String,
    pub(crate) debug_scroll: egui::Vec2,
    /// Persisted height of the active bottom editor panel.
    pub editor_panel_height: f32,
    pub extension_panel_height: f32,
    pub extension_filter: u8,
    /// Persisted width of the left sidebar.
    pub sidebar_width: f32,
    pub platform_pointer: Option<egui::Pos2>,
    pub analyzer_open: bool,
    pub analyzer_pre: bool,
    pub analyzer_post: bool,
    pub analyzer_resolution: usize,
    pub analyzer_speed: usize,
    pub analyzer_tilt: f32,
    pub analyzer_range: (f32, f32),
    /// Whether the F1 debug viewer is visible.
    pub debug_viewer_open: bool,
    /// Smoothed frames per second measured from builder frame times.
    pub fps: f32,
    /// Last frame duration in milliseconds.
    pub frame_time_ms: f32,
    /// Absolute change in frame duration from the previous frame.
    pub frame_jitter_ms: f32,
    #[serde(skip)]
    last_frame_instant: Option<std::time::Instant>,
    #[serde(skip)]
    last_frame_dt: Option<f64>,
    pub(crate) top_file_open: bool,
    initialized: bool,
    pub window_rects: BTreeMap<String, egui::Rect>,
}

fn default_project_doc() -> ProjectDoc {
    ProjectDoc {
        schema: notwig_core::SCHEMA_VERSION,
        revision: 0,
        meta: notwig_core::Meta {
            name: "Untitled".to_owned(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: notwig_core::SampleRate(48_000),
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        transport: notwig_core::TransportDoc::default(),
        tracks: BTreeMap::new(),
        track_order: notwig_core::TrackForest::default(),
        arranger: notwig_core::ArrangerState::default(),
        devices: BTreeMap::new(),
        chains: BTreeMap::new(),
        assets: notwig_core::AssetIndex::default(),
        routing: notwig_core::RoutingGraph::default(),
        automation: notwig_core::AutomationState::default(),
    }
}

impl Default for AppUiState {
    fn default() -> Self {
        Self {
            state: UiState::default(),
            intents: Vec::new(),
            extension_bottom_panel: None,
            extension_panel_keyboard: false,
            extension_audio_sub_editors: Vec::new(),
            show_notifications: false,
            show_help: false,
            combo_states: BTreeMap::new(),
            track_rows: BTreeMap::new(),
            last_track_rows: BTreeMap::new(),
            collapsed_tracks: BTreeSet::new(),
            timeline_width: 800.0,
            timeline_left: 230.0,
            arranger_header_width: 230.0,
            arranger_rect: Rect::NOTHING,
            last_pointer: None,
            loop_drag_start: None,
            drag_preview: None,
            clip_editor: None,
            clip_editor_content_rect: Rect::NOTHING,
            midi_editor: None,
            midi_editor_content_rect: Rect::NOTHING,
            automation_editor: None,
            automation_visible_tracks: BTreeSet::new(),
            device_drag: None,
            edit_focus: EditFocus::Timeline,
            last_touched_param: BTreeMap::new(),
            device_param_search: String::new(),
            device_param_scroll: 0.0,
            device_browser: None,
            show_info: true,
            currently_opened: Some(OpenedEditor::DeviceEditor),
            settings_open: false,
            settings_category: crate::settings::SettingsCategory::Audio,
            audio_draft: AudioSettingsValue::default(),
            shortcuts: Shortcuts::default(),
            commands: Vec::new(),
            command_palette: None,
            pending_builtin_command: None,
            shortcut_editor: crate::shell::commands::ShortcutEditorState::default(),
            dsp_open: false,
            render_open: false,
            render_start: notwig_core::TimeMus::zero(),
            render_end: notwig_core::TimeMus::zero(),
            render_options: crate::shell::intent::ExportOptions::default(),
            render_progress: None,
            project_picker_epoch: 0,
            project_picker_name: String::new(),
            project_picker_confirm_overwrite: false,
            extension_index_input: String::new(),
            debug_scroll: egui::Vec2::ZERO,
            editor_panel_height: 0.0,
            extension_panel_height: 0.0,
            extension_filter: 0,
            sidebar_width: 250.0,
            platform_pointer: None,
            analyzer_open: false,
            analyzer_pre: true,
            analyzer_post: false,
            analyzer_resolution: 1,
            analyzer_speed: 1,
            analyzer_tilt: 4.5,
            analyzer_range: (-100.0, 0.0),
            debug_viewer_open: false,
            fps: 0.0,
            frame_time_ms: 0.0,
            frame_jitter_ms: 0.0,
            last_frame_instant: None,
            last_frame_dt: None,
            top_file_open: false,
            initialized: false,
            window_rects: BTreeMap::new(),
        }
    }
}

impl AppUiState {
    /// Returns whether the command palette is currently open.
    #[must_use]
    pub fn command_palette_open(&self) -> bool {
        self.command_palette.is_some()
    }

    pub(crate) fn open_settings(&mut self, settings: &AudioSettingsView) {
        self.settings_open = true;
        self.settings_category = crate::settings::SettingsCategory::Audio;
        self.audio_draft = settings.current.clone();
        self.shortcut_editor.capture = None;
        self.shortcut_editor.filter.clear();
    }

    pub(crate) fn capture_shortcut(&mut self, input: &UiInput) {
        let Some(command_id) = self.shortcut_editor.capture.clone() else {
            return;
        };
        let captured = if input.key_escape {
            Some(None)
        } else {
            input.pressed_keys.first().map(|key| {
                Some(crate::shell::commands::KeyChord::from_modifiers(
                    *key,
                    egui::Modifiers {
                        alt: input.alt,
                        ctrl: input.ctrl,
                        shift: input.shift,
                        mac_cmd: false,
                        command: input.command,
                    },
                ))
            })
        };
        match captured {
            Some(Some(chord)) => {
                self.shortcuts.assign_id(&command_id, chord);
                self.shortcut_editor.capture = None;
            }
            Some(None) => self.shortcut_editor.capture = None,
            None => {}
        }
    }

    /// Opens the render dialog and resets its range to the project extent.
    pub fn open_render(&mut self, doc: &ProjectDoc) {
        self.render_open = true;
        self.render_start = notwig_core::TimeMus::zero();
        self.render_end = doc
            .arranger
            .clips
            .values()
            .map(|clip| clip.range.end)
            .max()
            .unwrap_or_else(|| notwig_core::TimeMus::new(4, 1));
    }

    /// Opens one extension bottom panel and closes the active editor panel.
    pub fn open_extension_bottom_panel(&mut self, panel_id: impl Into<String>) {
        self.close_editor();
        self.extension_bottom_panel = Some(panel_id.into());
    }

    /// Closes the active extension bottom panel.
    pub fn close_extension_bottom_panel(&mut self) {
        self.extension_bottom_panel = None;
    }

    /// Runs the non-drawing part of a frame before the extension tree is drawn.
    ///
    /// The builder entrypoint owns all drawing, but document sanitizing,
    /// file drops, drag previews, and keyboard shortcuts must run once per
    /// frame before widgets read their state.
    pub fn prepare_frame(
        &mut self,
        ui: &mut UiBuilder,
        doc: &ProjectDoc,
        files: &AudioFilesView,
        clipboard: &Clipboard,
        transport: &TransportView,
        dsp: &DspAnalysisView,
        audio_settings: &AudioSettingsView,
    ) {
        let input = ui.input().clone();
        let clipboard = self.prepare_inner(
            &input,
            doc,
            files,
            clipboard,
            transport,
            dsp,
            audio_settings,
        );
        if let Some(text) = clipboard {
            ui.copy_to_clipboard(text);
        }
    }

    fn prepare_inner(
        &mut self,
        input: &UiInput,
        doc: &ProjectDoc,
        files: &AudioFilesView,
        clipboard: &Clipboard,
        transport: &TransportView,
        dsp: &DspAnalysisView,
        audio_settings: &AudioSettingsView,
    ) -> Option<String> {
        self.intents.clear();
        if input.pressed_keys.contains(&egui::Key::F1) {
            self.debug_viewer_open = !self.debug_viewer_open;
        }
        let now = std::time::Instant::now();
        if let Some(previous) = self.last_frame_instant {
            let dt = now.duration_since(previous).as_secs_f64();
            if dt > 0.0 && dt < 1.0 {
                self.fps = 1.0 / dt as f32;
                self.frame_time_ms = (dt * 1000.0) as f32;
                if let Some(previous_dt) = self.last_frame_dt {
                    self.frame_jitter_ms = ((dt - previous_dt).abs() * 1000.0) as f32;
                }
                self.last_frame_dt = Some(dt);
            }
        }
        self.last_frame_instant = Some(now);
        if let Some(pos) = input.pointer_pos {
            self.last_pointer = Some(pos);
        }
        if let Some(pos) = self.platform_pointer {
            self.last_pointer = Some(pos);
        }
        self.sanitize(doc);
        self.last_track_rows = std::mem::take(&mut self.track_rows);
        self.handle_dropped_files(input, doc);
        self.update_drag_preview(input, doc, files);
        self.track_rows.clear();
        let clipboard = if let Some(command) = self.pending_builtin_command.take() {
            self.handle_shortcuts_inner(
                input,
                doc,
                clipboard,
                transport,
                dsp,
                audio_settings,
                Some(command),
            )
        } else {
            self.handle_shortcuts(input, doc, clipboard, transport, dsp, audio_settings)
        };
        self.extension_panel_keyboard = false;
        clipboard
    }

    pub fn set_platform_pointer(&mut self, pointer: Option<egui::Pos2>) {
        self.platform_pointer = pointer;
    }

    #[must_use]
    pub fn shortcuts(&self) -> &Shortcuts {
        &self.shortcuts
    }

    pub fn set_shortcuts(&mut self, shortcuts: Shortcuts) {
        self.shortcuts = shortcuts;
        let extension_commands = self.commands.clone();
        self.shortcuts.add_defaults(&extension_commands);
    }

    /// Replaces the extension command catalog and adds missing default
    /// bindings. Built-in commands remain authoritative.
    pub fn set_extension_commands(&mut self, commands: Vec<notwig_ext_core::CommandDescriptor>) {
        self.commands.clone_from(&commands);
        self.shortcuts.add_defaults(&commands);
    }

    /// Replaces the audio-editor sub-editors supplied by loaded extensions.
    ///
    /// An active extension sub-editor that disappears falls back to Audio
    /// Events instead of leaving the editor on a missing surface.
    pub fn set_extension_audio_sub_editors(
        &mut self,
        editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
    ) {
        self.extension_audio_sub_editors = editors;
        let still_present = self.clip_editor.as_ref().is_some_and(|state| {
            state
                .sub_editor
                .extension_id()
                .is_none_or(|id| self.extension_audio_sub_editors.iter().any(|e| e.id == id))
        });
        if !still_present {
            if let Some(state) = &mut self.clip_editor {
                state.switch_sub_editor(crate::audio_editor::AudioSubEditor::AudioEvents);
            }
        }
    }

    /// Returns the resolved command catalog.
    #[must_use]
    pub fn commands(&self) -> &[notwig_ext_core::CommandDescriptor] {
        &self.commands
    }

    #[must_use]
    pub fn take_shortcuts_dirty(&mut self) -> bool {
        self.shortcuts.take_dirty()
    }

    pub(crate) fn emit(&mut self, intent: UiIntent) {
        if !self.intents.contains(&intent) {
            self.intents.push(intent);
        }
    }

    pub fn open_clip_editor(&mut self, clip_id: notwig_core::ClipId) {
        self.extension_bottom_panel = None;
        self.currently_opened = Some(OpenedEditor::ClipEditor);
        self.clip_editor = Some(ClipEditorState::new(clip_id));
        self.midi_editor = None;
        self.automation_editor = None;
        self.edit_focus = EditFocus::ClipEditor;
    }

    pub fn open_midi_editor(&mut self, clip_id: notwig_core::ClipId) {
        self.extension_bottom_panel = None;
        self.currently_opened = Some(OpenedEditor::MidiEditor);
        self.midi_editor = Some(MidiEditorState::new(clip_id));
        self.clip_editor = None;
        self.automation_editor = None;
        self.edit_focus = EditFocus::MidiEditor;
    }

    pub fn open_automation_editor(
        &mut self,
        lane_id: notwig_core::AutomationLaneId,
        curve: notwig_core::Curve,
    ) {
        self.extension_bottom_panel = None;
        self.currently_opened = Some(OpenedEditor::AutomationEditor);
        self.automation_editor = Some(AutomationEditorState::new(lane_id, curve));
        self.clip_editor = None;
        self.midi_editor = None;
        self.edit_focus = EditFocus::AutomationEditor;
    }

    pub fn open_editor_for_clip(&mut self, doc: &ProjectDoc, clip_id: notwig_core::ClipId) {
        let Some(clip) = doc.arranger.clips.get(&clip_id) else {
            return;
        };
        let track_id = clip.track_id;
        let is_midi = matches!(clip.payload, notwig_core::ClipPayload::Midi(_));
        self.state.selection.select_clip(clip_id, track_id, false);
        if is_midi {
            self.open_midi_editor(clip_id);
        } else {
            self.open_clip_editor(clip_id);
        }
    }

    pub fn close_clip_editor(&mut self) {
        if matches!(
            self.currently_opened,
            Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
        ) {
            self.currently_opened = None;
        }
        self.clip_editor = None;
        self.midi_editor = None;
        self.automation_editor = None;
        self.edit_focus = EditFocus::Timeline;
    }

    pub fn close_midi_editor(&mut self) {
        self.close_clip_editor();
    }

    pub fn open_device_editor(&mut self) {
        self.extension_bottom_panel = None;
        self.currently_opened = Some(OpenedEditor::DeviceEditor);
        self.clip_editor = None;
        self.midi_editor = None;
        self.automation_editor = None;
        self.edit_focus = EditFocus::Timeline;
    }

    pub fn close_editor(&mut self) {
        self.extension_bottom_panel = None;
        self.currently_opened = None;
        self.clip_editor = None;
        self.midi_editor = None;
        self.automation_editor = None;
        self.edit_focus = EditFocus::Timeline;
    }

    pub fn toggle_device_editor(&mut self) {
        if self.currently_opened == Some(OpenedEditor::DeviceEditor) {
            self.close_editor();
        } else {
            self.open_device_editor();
        }
    }

    pub fn toggle_clip_editor(&mut self, doc: &ProjectDoc) {
        if matches!(
            self.currently_opened,
            Some(OpenedEditor::ClipEditor | OpenedEditor::MidiEditor)
        ) {
            self.close_clip_editor();
            return;
        }
        if let Some(clip_id) = self
            .state
            .selection
            .primary_clip()
            .filter(|clip_id| doc.arranger.clips.contains_key(clip_id))
        {
            self.open_editor_for_clip(doc, clip_id);
            return;
        }
        if let Some(clip_id) = self.selected_midi_clip(doc) {
            self.open_midi_editor(clip_id);
        } else if let Some(clip_id) = self.selected_audio_clip(doc) {
            self.open_clip_editor(clip_id);
        } else {
            self.currently_opened = Some(OpenedEditor::ClipEditor);
            self.clip_editor = None;
            self.midi_editor = None;
            self.edit_focus = EditFocus::ClipEditor;
        }
    }

    fn selected_audio_clip(&self, doc: &ProjectDoc) -> Option<notwig_core::ClipId> {
        self.selected_clip_of_kind(doc, |payload| {
            matches!(payload, notwig_core::ClipPayload::Audio(_))
        })
    }

    fn selected_midi_clip(&self, doc: &ProjectDoc) -> Option<notwig_core::ClipId> {
        self.selected_clip_of_kind(doc, |payload| {
            matches!(payload, notwig_core::ClipPayload::Midi(_))
        })
    }

    fn selected_clip_of_kind(
        &self,
        doc: &ProjectDoc,
        matches_kind: impl Fn(&notwig_core::ClipPayload) -> bool,
    ) -> Option<notwig_core::ClipId> {
        self.state
            .selection
            .primary_clip()
            .filter(|clip_id| {
                doc.arranger
                    .clips
                    .get(clip_id)
                    .is_some_and(|clip| matches_kind(&clip.payload))
            })
            .or_else(|| {
                self.state.selection.clips.iter().copied().find(|clip_id| {
                    doc.arranger
                        .clips
                        .get(clip_id)
                        .is_some_and(|clip| matches_kind(&clip.payload))
                })
            })
    }

    pub fn selected_track(&self, doc: &ProjectDoc) -> Option<TrackId> {
        self.state
            .selection
            .primary_track()
            .filter(|id| doc.tracks.contains_key(id))
            .or_else(|| {
                self.state
                    .selection
                    .tracks
                    .iter()
                    .copied()
                    .find(|id| doc.tracks.contains_key(id))
            })
    }

    fn row_rect(&self, track: TrackId) -> Option<Rect> {
        self.last_track_rows
            .get(&track)
            .or_else(|| self.track_rows.get(&track))
            .copied()
    }

    pub(crate) fn track_at(&self, y: f32) -> Option<TrackId> {
        self.last_track_rows
            .iter()
            .chain(self.track_rows.iter())
            .find(|(_, rect)| rect.contains(egui::pos2(rect.center().x, y)))
            .map(|(track, _)| *track)
    }

    pub(crate) fn zoom_to_fit(&mut self, doc: &ProjectDoc) {
        let end = doc
            .arranger
            .clips
            .values()
            .map(|clip| clip.range.end.as_f64())
            .fold(0.0, f64::max)
            .max(1.0);
        let width = (self.timeline_width - self.arranger_header_width).max(1.0);
        self.state.viewport.start = notwig_core::TimeMus::zero();
        self.state.viewport.pixels_per_beat = (width / end as f32).clamp(
            crate::state::Viewport::MIN_PPB,
            crate::state::Viewport::MAX_PPB,
        );
    }

    fn sanitize(&mut self, doc: &ProjectDoc) {
        self.state
            .selection
            .tracks
            .retain(|id| doc.tracks.contains_key(id));
        self.state
            .selection
            .clips
            .retain(|id| doc.arranger.clips.contains_key(id));
        self.state
            .selection
            .devices
            .retain(|id| doc.devices.contains_key(id));
        match self.currently_opened {
            Some(OpenedEditor::ClipEditor) => {
                let selected = self.selected_audio_clip(doc);
                match (
                    selected,
                    self.clip_editor.as_ref().map(|state| state.clip_id),
                ) {
                    (Some(id), Some(current)) if current == id => {}
                    (Some(id), _) => self.clip_editor = Some(ClipEditorState::new(id)),
                    (None, _) => self.clip_editor = None,
                }
            }
            Some(OpenedEditor::MidiEditor) => {
                let selected = self.selected_midi_clip(doc);
                match (
                    selected,
                    self.midi_editor.as_ref().map(|state| state.clip_id),
                ) {
                    (Some(id), Some(current)) if current == id => {}
                    (Some(id), _) => self.midi_editor = Some(MidiEditorState::new(id)),
                    (None, _) => self.midi_editor = None,
                }
            }
            _ => {}
        }
    }
}

#[doc(hidden)]
pub mod test_api {
    #[allow(clippy::wildcard_imports)]
    use super::*;

    pub fn handle_shortcuts(
        ui: &mut AppUiState,
        input: &UiInput,
        doc: &ProjectDoc,
        clipboard: &Clipboard,
        transport: &TransportView,
        dsp: &DspAnalysisView,
        audio_settings: &AudioSettingsView,
    ) -> Option<String> {
        ui.handle_shortcuts(input, doc, clipboard, transport, dsp, audio_settings)
    }

    pub fn set_extension_commands(
        ui: &mut AppUiState,
        commands: Vec<notwig_ext_core::CommandDescriptor>,
    ) {
        ui.set_extension_commands(commands);
    }

    pub fn set_extension_audio_sub_editors(
        ui: &mut AppUiState,
        editors: Vec<notwig_ext_core::AudioSubEditorDescriptor>,
    ) {
        ui.set_extension_audio_sub_editors(editors);
    }

    pub fn open_command_palette(ui: &mut AppUiState) {
        ui.open_command_palette();
    }

    #[must_use]
    pub fn command_palette_open(ui: &AppUiState) -> bool {
        ui.command_palette.is_some()
    }

    pub fn command_context(
        ui: &AppUiState,
        doc: &ProjectDoc,
        transport: &TransportView,
        dsp: &DspAnalysisView,
    ) -> notwig_ext_core::CommandContext {
        ui.command_context(doc, transport, dsp)
    }

    pub fn begin_shortcut_capture(
        ui: &mut AppUiState,
        command: crate::shell::commands::ShortcutCommand,
    ) {
        ui.shortcut_editor.capture = Some(command.id().to_owned());
    }

    pub fn capture_shortcut(ui: &mut AppUiState, input: &UiInput) {
        ui.capture_shortcut(input);
    }

    pub fn row_rect(ui: &AppUiState, track: TrackId) -> Option<egui::Rect> {
        ui.row_rect(track)
    }
}
