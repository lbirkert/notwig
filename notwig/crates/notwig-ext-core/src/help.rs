//! Help window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the help window.
#[teilbar_ext::teilbar_ext_trait]
pub trait Help {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the help window. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, Help, id = "notwig.help", count = 1)]
pub struct HelpEp;

/// Default host implementation of the help window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreHelp;

impl Help for CoreHelp {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the help window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
    pack.adds(HelpEp, || CoreHelp);
}
