//! Bottom panel extension definition.

use teilbar_ext::ExtensionPack;

/// Extension-drawn bottom panel with a validated panel frame.
#[teilbar_ext::teilbar_ext_trait]
pub trait BottomPanel {
    async fn descriptor(
        &self,
        cx: &::teilbar_ext::Cx,
    ) -> Result<notwig_core::extension_bottom::BottomPanelDescriptor, ::teilbar_ext::ExtensionError>;

    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        context: notwig_core::extension_bottom::BottomPanelContext,
    ) -> Result<notwig_core::extension_bottom::BottomPanelFrame, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for bottom panels.
#[teilbar_ext::teilbar_ext_point(PACK, BottomPanel, id = "notwig.bottom_panel", count = 0..)]
pub struct BottomPanelEp;

/// Registers the bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(BottomPanelEp);
}
