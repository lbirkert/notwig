//! Recovery dialog extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the recovery dialog.
#[teilbar_ext::teilbar_ext_trait]
pub trait Recovery {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the recovery dialog. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, Recovery, id = "notwig.recovery", count = 1)]
pub struct RecoveryEp;

/// Default host implementation of the recovery dialog.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRecovery;

impl Recovery for CoreRecovery {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the recovery dialog point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RecoveryEp);
    pack.adds(RecoveryEp, || CoreRecovery);
}
