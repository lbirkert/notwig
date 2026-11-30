//! Extension-defined editor bottom panels.

use serde::{Deserialize, Serialize};

use crate::command::CommandEffect;
use crate::context::ThemeSnapshot;
use crate::extension_point::ExtensionPoint;
use crate::panel_frame::{PanelFrame, PanelInput};
use crate::rpc::ExtensionError;

/// Extension point for editor bottom panels.
///
/// The shell keeps at most one bottom panel open at a time, selected by a
/// stable panel id.
pub const EP_NOTWIG_BOTTOM_PANEL: ExtensionPoint<dyn BottomPanelExtension> =
    ExtensionPoint::typed("notwig.bottom_panel");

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
pub struct BottomPanelResponse {
    /// Host-owned edits requested by this frame.
    pub effect: CommandEffect,
}

impl Default for BottomPanelResponse {
    fn default() -> Self {
        Self {
            effect: CommandEffect::None,
        }
    }
}

impl BottomPanelResponse {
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

/// Author-facing extension-drawn bottom panel.
///
/// Implementations own their egui context and any panel state, then return the
/// validated frame and requested host edits.
#[notwig_ext_api::notwig_ext_trait("notwig.bottom_panel@1")]
pub trait BottomPanelExtension {
    /// Returns the panel metadata used by the host shell.
    async fn descriptor(&self) -> Result<BottomPanelDescriptor, ExtensionError>;

    /// Draws the panel and returns requested host edits.
    async fn draw(&self, context: BottomPanelContext) -> Result<BottomPanelFrame, ExtensionError>;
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
