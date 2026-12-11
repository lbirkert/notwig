//! Device browser extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the device browser.
#[teilbar_ext_trait]
pub trait DeviceBrowser {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the device browser. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DeviceBrowser, count = 1)]
pub struct DeviceBrowserEp;

/// Default host implementation of the device browser.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceBrowser;

impl DeviceBrowser for CoreDeviceBrowser {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            crate::chrome::region::device_browser_window(&mut ui, state);
        });
        Ok(ui)
    }
}

/// Registers the device browser point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceBrowserEp);
    pack.adds(DeviceBrowserEp, || CoreDeviceBrowser);
}
