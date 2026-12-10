//! Device panel extension definition.

use teilbar_ext::ExtensionPack;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext::teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<String, ::teilbar_ext::ExtensionError>;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: crate::extensions::DeviceDrawContext,
    ) -> Result<notwig_ext_core::PanelFrame, ::teilbar_ext::ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext::teilbar_ext_point(PACK, DevicePanel, id = "notwig.device_panel", count = 0..)]
pub struct DevicePanelEp;

/// Registers the device panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DevicePanelEp);
}
