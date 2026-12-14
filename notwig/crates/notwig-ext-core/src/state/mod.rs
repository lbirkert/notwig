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

/// Takes a state object out of the shared store for a draw call.
///
/// Panes only take the slices they need and put them back before returning,
/// so other extensions observe the current values.
pub fn take<T: ExtensionState + Default>(cx: &ExtensionContext) -> T {
    let mut state = cx
        .state::<T>()
        .unwrap_or_else(|| panic!("extension state {} is not registered", T::state_id()));
    std::mem::take(&mut *state)
}

/// Clones a state object for read-only use without emptying the shared slot.
///
/// Use this for projection/document slices that must remain visible to later
/// extensions in the same frame.
pub fn read<T: ExtensionState + Clone>(cx: &ExtensionContext) -> T {
    let state = cx
        .state::<T>()
        .unwrap_or_else(|| panic!("extension state {} is not registered", T::state_id()));
    (*state).clone()
}

/// Puts a state object back into the shared store after a draw call.
pub fn store<T: ExtensionState>(cx: &ExtensionContext, value: T) {
    let mut state = cx
        .state::<T>()
        .unwrap_or_else(|| panic!("extension state {} is not registered", T::state_id()));
    *state = value;
}

/// Declares every host-owned state object used by the application.
///
/// Each responsibility is a separate state value so extensions only take the
/// slices they actually need.
pub fn load(pack: &mut ::teilbar::prelude::ExtensionPack) {
    pack.defines_state::<ProjectDoc>();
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
    pack.defines_state::<DeviceRegistry>();
    pack.defines_state::<AppShellState>();
    pack.defines_state::<AppTimelineState>();
    pack.defines_state::<AppEditorState>();
    pack.defines_state::<AppCommandState>();
    pack.defines_state::<AppSettingsState>();
    pack.defines_state::<AppRenderState>();
    pack.defines_state::<AppProjectPickerState>();
    pack.defines_state::<AppAnalyzerState>();
    pack.defines_state::<AppDebugState>();
    pack.defines_state::<WaveformCache>();
}
