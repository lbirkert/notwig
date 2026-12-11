//! Top toolbar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar_ext::ExtensionPack;

/// Draws the top toolbar.
#[teilbar_ext::teilbar_ext_trait]
pub trait TopBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the top toolbar. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, TopBar, count = 1)]
pub struct TopBarEp;

/// Core implementation: draws the top bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreTopBar;

impl TopBar for CoreTopBar {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        mut ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::shell::views::shell::chrome_drawers::TopBarDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the top bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(TopBarEp);
    pack.adds(TopBarEp, || CoreTopBar);
}
