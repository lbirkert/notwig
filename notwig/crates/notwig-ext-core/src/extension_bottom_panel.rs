//! Extension bottom panel extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the extension bottom panel.
#[teilbar_ext::teilbar_ext_trait]
pub trait ExtensionBottomPanel {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the extension bottom panel. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(
    PACK,
    ExtensionBottomPanel,
    id = "notwig.extension_bottom_panel",
    count = 1
)]
pub struct ExtensionBottomPanelEp;

/// Default host implementation of the extension bottom panel.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreExtensionBottomPanel;

impl ExtensionBottomPanel for CoreExtensionBottomPanel {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.extension_bottom_panel.clone());
        ::core::future::ready(()).await;
        Ok(match drawer {
            Some(drawer) => {
                drawer.draw(&mut ui);
                ui
            }
            None => ui,
        })
    }
}

/// Registers the extension bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ExtensionBottomPanelEp);
    pack.adds(ExtensionBottomPanelEp, || CoreExtensionBottomPanel);
}
