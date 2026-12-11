//! Status bar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the status bar.
#[teilbar_ext_trait]
pub trait StatusBar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the status bar. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, StatusBar, count = 1)]
pub struct StatusBarEp;

/// Core implementation: draws the status bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreStatusBar;

impl StatusBar for CoreStatusBar {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        mut ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        ::core::future::ready(()).await;
        crate::shell::views::shell::chrome_drawers::StatusBarDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the status bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(StatusBarEp);
    pack.adds(StatusBarEp, || CoreStatusBar);
}
