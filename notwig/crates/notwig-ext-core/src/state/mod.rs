pub mod runtime;

pub use notwig_core::Clipboard;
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

/// Declares the shared state objects supplied by the host.
pub fn load(pack: &mut ::teilbar::prelude::ExtensionPack) {
    pack.defines_state::<notwig_core::ProjectDoc>();
    pack.defines_state::<TransportView>();
    pack.defines_state::<MetersView>();
    pack.defines_state::<AudioFilesView>();
    pack.defines_state::<AudioSettingsView>();
    pack.defines_state::<EngineView>();
    pack.defines_state::<DspAnalysisView>();
    pack.defines_state::<ProjectRuntimeView>();
    pack.defines_state::<RecordingTakesView>();
    pack.defines_state::<Clipboard>();
    pack.defines_state::<ExtensionsView>();
    pack.defines_state::<ExtensionIconsView>();
    pack.defines_state::<ExtensionIndexView>();
    pack.defines_state::<notwig_core::dsp::DeviceRegistry>();
    pack.defines_state::<notwig_ui::waveform::WaveformCache>();
}
