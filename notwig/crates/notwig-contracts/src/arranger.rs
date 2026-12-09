//! Arranger region extension contract.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;
use crate::ui_builder::UiBuilder;

/// Extension point for the arranger region.
pub const EP_NOTWIG_ARRANGER: ExtensionPoint<dyn ArrangerExtension> =
    ExtensionPoint::typed_single("notwig.arranger");

/// Draws the arranger region.
#[notwig_ext_api::notwig_ext_trait]
pub trait ArrangerExtension: Send + Sync {
    /// Draws the arranger into `ui`.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
