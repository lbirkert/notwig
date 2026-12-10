//! Device browser extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the device browser.
#[teilbar_ext::teilbar_ext_trait]
pub trait DeviceBrowser {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the device browser. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, DeviceBrowser, id = "notwig.device_browser", count = 1)]
pub struct DeviceBrowserEp;

/// Default host implementation of the device browser.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceBrowser;

impl DeviceBrowser for CoreDeviceBrowser {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the device browser point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceBrowserEp);
    pack.adds(DeviceBrowserEp, || CoreDeviceBrowser);
}
