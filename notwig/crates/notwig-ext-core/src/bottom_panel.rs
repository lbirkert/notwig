//! Bottom panel extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn bottom panel with a validated panel frame.
#[teilbar_ext_trait]
pub trait BottomPanel {
    async fn descriptor(
        &self,
        cx: &ExtensionContext,
    ) -> Result<BottomPanelDescriptor, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: BottomPanelContext,
    ) -> Result<BottomPanelFrame, ExtensionError>;
}

/// Stable host point id for bottom panels.
#[teilbar_ext_point(PACK, BottomPanel, count = 0..)]
pub struct BottomPanelEp;

/// Registers the bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(BottomPanelEp);
}

use serde::{Deserialize, Serialize};

use crate::commands::CommandEffect;
use crate::device_panel::context::ThemeSnapshot;
use crate::device_panel::panel_frame::{PanelFrame, PanelInput};

/// Maximum length of a bottom-panel title.
pub const MAX_BOTTOM_PANEL_TITLE_BYTES: usize = 64;

/// Resolved metadata for one extension bottom panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BottomPanelDescriptor {
    /// Stable panel id used by commands and host state.
    pub id: String,
    /// Panel title shown in menus and headers.
    pub title: String,
    /// Ordering hint for panel pickers.
    #[serde(default)]
    pub order: i32,
    /// Owning extension id.
    #[serde(default)]
    pub extension_id: Option<String>,
}

/// Bounded state supplied to an extension-drawn bottom panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BottomPanelContext {
    /// Stable panel id.
    pub panel_id: String,
    /// Document revision at snapshot time.
    pub revision: u64,
    /// Panel input snapshot.
    pub input: PanelInput,
    /// Host theme snapshot.
    pub theme: ThemeSnapshot,
}

/// Result returned by one bottom-panel draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BottomPanelDrawResponse {
    /// Host-owned edits requested by this frame.
    pub effect: CommandEffect,
}

impl Default for BottomPanelDrawResponse {
    fn default() -> Self {
        Self {
            effect: CommandEffect::None,
        }
    }
}

impl BottomPanelDrawResponse {
    /// Returns a response with no edits.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }
}

/// Serialized frame returned by an extension bottom panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BottomPanelFrame {
    /// Tessellated guest UI.
    pub panel: PanelFrame,
    /// Host-owned edits requested by this frame.
    pub effect: CommandEffect,
}

impl BottomPanelFrame {
    /// Validates the panel payload and edit budget.
    pub fn validate(&self) -> Result<(), String> {
        self.panel
            .validate()
            .map_err(|error| format!("invalid bottom-panel frame: {error}"))?;
        self.effect
            .validate_limits()
            .map_err(|error| format!("bottom panel {error}"))?;
        Ok(())
    }
}

/// Host-side drawer for extension bottom panels.
pub trait BottomPanelHost {
    /// Draws the panel identified by `panel_id`.
    fn draw_bottom_panel(
        &mut self,
        panel_id: &str,
        context: &BottomPanelContext,
    ) -> Option<BottomPanelFrame>;
}
