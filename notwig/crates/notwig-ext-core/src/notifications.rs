//! Notifications window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the notifications window.
#[teilbar_ext_trait]
pub trait Notifications {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the notifications window. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, Notifications, count = 1)]
pub struct NotificationsEp;

/// Default host implementation of the notifications window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreNotifications;

impl Notifications for CoreNotifications {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::chrome::chrome_drawers::NotificationsDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the notifications window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(NotificationsEp);
    pack.adds(NotificationsEp, || CoreNotifications);
}
