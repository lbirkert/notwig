//! Notifications window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the notifications window.
#[teilbar_ext::teilbar_ext_trait]
pub trait Notifications {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the notifications window. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, Notifications, id = "notwig.notifications", count = 0..=1)]
pub struct NotificationsEp;

/// Registers the notifications window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(NotificationsEp);
}
