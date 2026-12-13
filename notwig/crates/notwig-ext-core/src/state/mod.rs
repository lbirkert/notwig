use notwig_core::ProjectDoc;
use notwig_core::dsp::DeviceRegistry;
use notwig_ui::waveform::WaveformCache;
use teilbar::prelude::*;

use crate::clipboard::Clipboard;

mod automation;
mod notifications;
mod runtime;
mod ui;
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
pub use ui::{
    AppAnalyzerState, AppCommandState, AppDebugState, AppEditorState, AppProjectPickerState,
    AppRenderState, AppSettingsState, AppShellState, AppTimelineState, AppUiState,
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

/// Extension point for shell state: windows, panels, notifications, intents.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppShellExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppShellState, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppShellState) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppShellExtension, count = 1)]
pub struct AppShellEp;

/// Extension point for timeline state: selection, viewport, snap, and geometry.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppTimelineExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppTimelineState, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        state: AppTimelineState,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppTimelineExtension, count = 1)]
pub struct AppTimelineEp;

/// Extension point for editor state owned by the clip/MIDI/automation/device editors.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppEditorExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppEditorState, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppEditorState)
    -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppEditorExtension, count = 1)]
pub struct AppEditorEp;

/// Extension point for shortcut and command-palette state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppCommandExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppCommandState, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        state: AppCommandState,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppCommandExtension, count = 1)]
pub struct AppCommandEp;

/// Extension point for the settings window state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppSettingsExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppSettingsState, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        state: AppSettingsState,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppSettingsExtension, count = 1)]
pub struct AppSettingsEp;

/// Extension point for the render window state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppRenderExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppRenderState, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppRenderState)
    -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppRenderExtension, count = 1)]
pub struct AppRenderEp;

/// Extension point for the project picker window state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppProjectPickerExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppProjectPickerState, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        state: AppProjectPickerState,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppProjectPickerExtension, count = 1)]
pub struct AppProjectPickerEp;

/// Extension point for the spectrum analyzer state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppAnalyzerExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppAnalyzerState, ExtensionError>;
    async fn set(
        &self,
        cx: &ExtensionContext,
        state: AppAnalyzerState,
    ) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppAnalyzerExtension, count = 1)]
pub struct AppAnalyzerEp;

/// Extension point for the F1 debug viewer state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppDebugExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppDebugState, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppDebugState) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppDebugExtension, count = 1)]
pub struct AppDebugEp;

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
        tracks: std::collections::BTreeMap::new(),
        track_order: notwig_core::TrackForest::default(),
        arranger: notwig_core::ArrangerState::default(),
        devices: std::collections::BTreeMap::new(),
        chains: std::collections::BTreeMap::new(),
        assets: notwig_core::AssetIndex::default(),
        routing: notwig_core::RoutingGraph::default(),
        automation: notwig_core::AutomationState::default(),
    }
}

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
pub struct CoreAppShellState {
    data: std::sync::Arc<std::sync::Mutex<AppShellState>>,
}

impl Default for CoreAppShellState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppShellState::default())),
        }
    }
}

impl AppShellExtension for CoreAppShellState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppShellState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application shell state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppShellState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application shell state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppTimelineState {
    data: std::sync::Arc<std::sync::Mutex<AppTimelineState>>,
}

impl Default for CoreAppTimelineState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppTimelineState::default())),
        }
    }
}

impl AppTimelineExtension for CoreAppTimelineState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppTimelineState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application timeline state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppTimelineState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application timeline state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppEditorState {
    data: std::sync::Arc<std::sync::Mutex<AppEditorState>>,
}

impl Default for CoreAppEditorState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppEditorState::default())),
        }
    }
}

impl AppEditorExtension for CoreAppEditorState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppEditorState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application editor state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppEditorState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application editor state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppCommandState {
    data: std::sync::Arc<std::sync::Mutex<AppCommandState>>,
}

impl Default for CoreAppCommandState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppCommandState::default())),
        }
    }
}

impl AppCommandExtension for CoreAppCommandState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppCommandState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application command state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppCommandState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application command state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppSettingsState {
    data: std::sync::Arc<std::sync::Mutex<AppSettingsState>>,
}

impl Default for CoreAppSettingsState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppSettingsState::default())),
        }
    }
}

impl AppSettingsExtension for CoreAppSettingsState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppSettingsState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application settings state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppSettingsState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application settings state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppRenderState {
    data: std::sync::Arc<std::sync::Mutex<AppRenderState>>,
}

impl Default for CoreAppRenderState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppRenderState::default())),
        }
    }
}

impl AppRenderExtension for CoreAppRenderState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppRenderState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application render state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppRenderState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application render state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppProjectPickerState {
    data: std::sync::Arc<std::sync::Mutex<AppProjectPickerState>>,
}

impl Default for CoreAppProjectPickerState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppProjectPickerState::default())),
        }
    }
}

impl AppProjectPickerExtension for CoreAppProjectPickerState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppProjectPickerState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application project picker state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppProjectPickerState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application project picker state lock poisoned"))? =
            state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppAnalyzerState {
    data: std::sync::Arc<std::sync::Mutex<AppAnalyzerState>>,
}

impl Default for CoreAppAnalyzerState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppAnalyzerState::default())),
        }
    }
}

impl AppAnalyzerExtension for CoreAppAnalyzerState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppAnalyzerState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application analyzer state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppAnalyzerState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application analyzer state lock poisoned"))? = state;
        Ok(())
    }
}

#[derive(Clone)]
pub struct CoreAppDebugState {
    data: std::sync::Arc<std::sync::Mutex<AppDebugState>>,
}

impl Default for CoreAppDebugState {
    fn default() -> Self {
        Self {
            data: std::sync::Arc::new(std::sync::Mutex::new(AppDebugState::default())),
        }
    }
}

impl AppDebugExtension for CoreAppDebugState {
    async fn get(&self, _cx: &ExtensionContext) -> Result<AppDebugState, ExtensionError> {
        self.data
            .lock()
            .map(|state| state.clone())
            .map_err(|_| ExtensionError::new("application debug state lock poisoned"))
    }

    async fn set(
        &self,
        _cx: &ExtensionContext,
        state: AppDebugState,
    ) -> Result<(), ExtensionError> {
        *self
            .data
            .lock()
            .map_err(|_| ExtensionError::new("application debug state lock poisoned"))? = state;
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
    pack.defines(AppShellEp);
    pack.adds(AppShellEp, CoreAppShellState::default);
    pack.defines(AppTimelineEp);
    pack.adds(AppTimelineEp, CoreAppTimelineState::default);
    pack.defines(AppEditorEp);
    pack.adds(AppEditorEp, CoreAppEditorState::default);
    pack.defines(AppCommandEp);
    pack.adds(AppCommandEp, CoreAppCommandState::default);
    pack.defines(AppSettingsEp);
    pack.adds(AppSettingsEp, CoreAppSettingsState::default);
    pack.defines(AppRenderEp);
    pack.adds(AppRenderEp, CoreAppRenderState::default);
    pack.defines(AppProjectPickerEp);
    pack.adds(AppProjectPickerEp, CoreAppProjectPickerState::default);
    pack.defines(AppAnalyzerEp);
    pack.adds(AppAnalyzerEp, CoreAppAnalyzerState::default);
    pack.defines(AppDebugEp);
    pack.adds(AppDebugEp, CoreAppDebugState::default);
    pack.defines(AppWaveformsEp);
    pack.adds(AppWaveformsEp, CoreAppWaveforms::default);
}
