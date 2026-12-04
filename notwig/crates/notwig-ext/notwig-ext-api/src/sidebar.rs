//! Sidebar region extension contract.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;
use crate::ui_builder::UiBuilder;

/// Extension point for the sidebar region.
pub const EP_NOTWIG_SIDEBAR: ExtensionPoint<dyn SidebarExtension> =
    ExtensionPoint::typed_single("notwig.sidebar");

/// Draws the left sidebar region.
#[notwig_ext_api::notwig_ext_trait]
pub trait SidebarExtension: Send + Sync {
    /// Draws the sidebar into `ui`.
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
