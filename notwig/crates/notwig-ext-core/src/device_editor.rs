//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::regions::DeviceEditorRegion;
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
#[teilbar_ext::teilbar_ext_point(PACK, DeviceEditor, count = 1)]
pub struct DeviceEditorEp;

/// Core implementation: draws the device editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceEditor;

impl DeviceEditor for CoreDeviceEditor {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderDeviceEditorRegion.draw(state, ui))
        })
    }
}

/// Registers the device editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
    pack.adds(DeviceEditorEp, || CoreDeviceEditor);
}
