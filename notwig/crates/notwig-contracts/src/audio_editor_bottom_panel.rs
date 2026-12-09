//! Audio-editor bottom-panel extension contract.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;
use crate::ui_builder::UiBuilder;

/// Extension point for the audio-editor bottom panel.
pub const EP_NOTWIG_AUDIO_EDITOR_BOTTOM_PANEL: ExtensionPoint<dyn AudioEditorBottomPanelExtension> =
    ExtensionPoint::typed_single("notwig.audio_editor_bottom_panel");

/// Draws the audio-editor bottom panel.
#[notwig_ext_api::notwig_ext_trait]
pub trait AudioEditorBottomPanelExtension: Send + Sync {
    /// Draws the panel into `ui`.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
