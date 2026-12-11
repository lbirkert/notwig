//! Device panel extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(&self, cx: &ExtensionContext) -> Result<String, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: crate::extensions::DeviceDrawContext,
    ) -> Result<notwig_ext_core::PanelFrame, ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext_point(PACK, DevicePanel, count = 0..)]
pub struct DevicePanelEp;

/// Registers the device panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DevicePanelEp);
}
