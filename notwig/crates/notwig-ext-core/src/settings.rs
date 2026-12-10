//! Settings window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the settings window.
#[teilbar_ext::teilbar_ext_trait]
pub trait Settings {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the settings window. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, Settings, id = "notwig.settings", count = 0..=1)]
pub struct SettingsEp;

/// Registers the settings window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SettingsEp);
}
