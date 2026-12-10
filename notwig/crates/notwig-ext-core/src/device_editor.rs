//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the device editor.
#[teilbar_ext::teilbar_ext_trait]
pub trait DeviceEditor {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the device editor. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, DeviceEditor, id = "notwig.device_editor", count = 0..=1)]
pub struct DeviceEditorEp;

/// Registers the device editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
}
