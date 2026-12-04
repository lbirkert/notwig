//! Extension-defined editor bottom panels.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;

pub use notwig_core::extension_bottom::*;

/// Extension point for editor bottom panels.
pub const EP_NOTWIG_BOTTOM_PANEL: ExtensionPoint<dyn BottomPanelExtension> =
    ExtensionPoint::typed(notwig_core::NOTWIG_BOTTOM_PANEL_POINT);

/// Author-facing extension-drawn bottom panel.
#[notwig_ext_api::notwig_ext_trait]
pub trait BottomPanelExtension {
    async fn descriptor(&self) -> Result<BottomPanelDescriptor, ExtensionError>;

    async fn draw(&self, context: BottomPanelContext) -> Result<BottomPanelFrame, ExtensionError>;
}
