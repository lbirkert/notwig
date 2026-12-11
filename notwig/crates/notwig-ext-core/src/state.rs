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

/// Shared application state values, keyed by string.
#[derive(Debug, Default)]
pub struct AppStateValues {
    values: std::sync::Mutex<std::collections::BTreeMap<String, String>>,
}

impl AppStateValues {
    pub fn get(&self, key: &str) -> Option<String> {
        self.values.lock().ok()?.get(key).cloned()
    }

    pub fn set(&self, key: String, value: Option<String>) {
        if let Ok(mut values) = self.values.lock() {
            if let Some(value) = value {
                values.insert(key, value);
            } else {
                values.remove(&key);
            }
        }
    }
}

/// Extension point for reading and updating application state.
#[teilbar::prelude::teilbar_ext_trait]
pub trait AppStateExtension {
    async fn get(
        &self,
        cx: &ExtensionContext,
        key: String,
    ) -> Result<Option<String>, ExtensionError>;

    async fn set(
        &self,
        cx: &ExtensionContext,
        key: String,
        value: Option<String>,
    ) -> Result<(), ExtensionError>;

    async fn show_info(&self, cx: &ExtensionContext) -> Result<bool, ExtensionError>;
    async fn sidebar_width(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError>;
    async fn set_sidebar_width(
        &self,
        cx: &ExtensionContext,
        width: f32,
    ) -> Result<(), ExtensionError>;
    async fn set_show_info(&self, cx: &ExtensionContext, show: bool) -> Result<(), ExtensionError>;
    async fn extension_panel(
        &self,
        cx: &ExtensionContext,
    ) -> Result<Option<String>, ExtensionError>;
    async fn extension_panel_height(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError>;
    async fn editor_panel_height(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError>;
    async fn opened_editor(&self, cx: &ExtensionContext) -> Result<u8, ExtensionError>;
    async fn has_editor(&self, cx: &ExtensionContext, editor: u8) -> Result<bool, ExtensionError>;
    async fn frame_ptr(&self, cx: &ExtensionContext) -> Result<u64, ExtensionError>;
}

#[teilbar::prelude::teilbar_ext_point(crate::PACK, AppStateExtension, count = 1)]
pub struct AppStateEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppState;

impl AppStateExtension for CoreAppState {
    async fn get(
        &self,
        cx: &ExtensionContext,
        key: String,
    ) -> Result<Option<String>, ExtensionError> {
        Ok(cx
            .state::<AppStateValues>()
            .and_then(|values| values.get(&key)))
    }

    async fn set(
        &self,
        cx: &ExtensionContext,
        key: String,
        value: Option<String>,
    ) -> Result<(), ExtensionError> {
        if let Some(values) = cx.state::<AppStateValues>() {
            values.set(key, value);
        }
        Ok(())
    }

    async fn show_info(&self, cx: &ExtensionContext) -> Result<bool, ExtensionError> {
        Ok(self.get(cx, "show_info".into()).await?.as_deref() == Some("1"))
    }
    async fn sidebar_width(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError> {
        Ok(self
            .get(cx, "sidebar_width".into())
            .await?
            .and_then(|v| v.parse().ok())
            .unwrap_or(250.0))
    }
    async fn set_sidebar_width(
        &self,
        cx: &ExtensionContext,
        width: f32,
    ) -> Result<(), ExtensionError> {
        self.set(cx, "sidebar_width".into(), Some(width.to_string()))
            .await
    }
    async fn set_show_info(&self, cx: &ExtensionContext, show: bool) -> Result<(), ExtensionError> {
        self.set(
            cx,
            "show_info".into(),
            Some(if show { "1" } else { "0" }.into()),
        )
        .await
    }
    async fn extension_panel(
        &self,
        cx: &ExtensionContext,
    ) -> Result<Option<String>, ExtensionError> {
        self.get(cx, "extension_panel".into()).await
    }
    async fn extension_panel_height(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError> {
        Ok(self
            .get(cx, "extension_panel_height".into())
            .await?
            .and_then(|v| v.parse().ok())
            .unwrap_or(300.0))
    }
    async fn editor_panel_height(&self, cx: &ExtensionContext) -> Result<f32, ExtensionError> {
        Ok(self
            .get(cx, "editor_panel_height".into())
            .await?
            .and_then(|v| v.parse().ok())
            .unwrap_or(120.0))
    }
    async fn opened_editor(&self, cx: &ExtensionContext) -> Result<u8, ExtensionError> {
        Ok(self
            .get(cx, "opened_editor".into())
            .await?
            .and_then(|v| v.parse().ok())
            .unwrap_or(255))
    }
    async fn has_editor(&self, cx: &ExtensionContext, editor: u8) -> Result<bool, ExtensionError> {
        Ok(self.get(cx, format!("editor.{editor}")).await?.as_deref() == Some("1"))
    }
    async fn frame_ptr(&self, cx: &ExtensionContext) -> Result<u64, ExtensionError> {
        Ok(self
            .get(cx, "frame_ptr".into())
            .await?
            .and_then(|v| v.parse().ok())
            .unwrap_or(0))
    }
}

pub fn load(pack: &mut ::teilbar::prelude::ExtensionPack) {
    pack.defines(AppStateEp);
    pack.adds(AppStateEp, || CoreAppState);
}
