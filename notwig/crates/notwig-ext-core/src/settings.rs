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
#[teilbar_ext::teilbar_ext_point(PACK, Settings, id = "notwig.settings", count = 1)]
pub struct SettingsEp;

/// Default host implementation of the settings window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSettings;

impl Settings for CoreSettings {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the settings window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SettingsEp);
    pack.adds(SettingsEp, || CoreSettings);
}
