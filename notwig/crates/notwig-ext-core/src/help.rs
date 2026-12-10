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
#[teilbar_ext::teilbar_ext_point(PACK, Help, id = "notwig.help", count = 0..=1)]
pub struct HelpEp;

/// Registers the help window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
}
