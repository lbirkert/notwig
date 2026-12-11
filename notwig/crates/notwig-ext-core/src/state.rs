use notwig_core::TrackId;
use teilbar::prelude::*;

use crate::shell::widgets::SnapSettings;

mod notifications;
mod viewport;

pub use notifications::{Notification, NotificationKind};
pub use notwig_core::selection::{ArrangerSelection as Selection, SelectionGroup, TimeSelection};
pub use viewport::Viewport;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditFocus {
    #[default]
    Timeline,
    ClipEditor,
    MidiEditor,
    AutomationEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenedEditor {
    DeviceEditor,
    ClipEditor,
    MidiEditor,
    AutomationEditor,
}

#[derive(Debug, Clone, Default, PartialEq)]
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

/// Typed application state shared with extensions.
#[derive(Debug, Default)]
pub struct AppStateValues(std::sync::Mutex<AppStateData>);

/// Cloneable typed snapshot of the application state.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AppStateData {
    pub show_info: bool,
    pub sidebar_width: f32,
    pub extension_panel: Option<String>,
    pub extension_panel_height: f32,
    pub editor_panel_height: f32,
    pub opened_editor: u8,
    pub clip_editor: bool,
    pub midi_editor: bool,
    pub automation_editor: bool,
}

impl AppStateValues {
    pub fn snapshot(&self) -> AppStateData {
        self.0.lock().map_or_default(|state| state.clone())
    }
    pub fn update(&self, state: AppStateData) {
        if let Ok(mut current) = self.0.lock() {
            *current = state;
        }
    }
}

/// Extension point for reading and updating application state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppStateExtension {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppStateData, ExtensionError>;
    async fn set(&self, cx: &ExtensionContext, state: AppStateData) -> Result<(), ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppStateExtension, count = 1)]
pub struct AppStateEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppState;

impl AppStateExtension for CoreAppState {
    async fn get(&self, cx: &ExtensionContext) -> Result<AppStateData, ExtensionError> {
        Ok(cx
            .state::<AppStateValues>()
            .map_or_default(|v| v.snapshot()))
    }

    async fn set(&self, cx: &ExtensionContext, state: AppStateData) -> Result<(), ExtensionError> {
        if let Some(values) = cx.state::<AppStateValues>() {
            values.update(state);
        }
        Ok(())
    }
}

pub fn load(pack: &mut ::teilbar::prelude::ExtensionPack) {
    pack.defines(AppStateEp);
    pack.adds(AppStateEp, || CoreAppState);
}
