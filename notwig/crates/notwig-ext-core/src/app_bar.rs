//! Application bar extension definition.

use crate::PACK;
use teilbar_ext::ExtensionPack;

/// Draws the application bar.
#[teilbar_ext::teilbar_ext_trait]
pub trait AppBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the application bar. Exactly one implementation is active.
#[teilbar_ext::teilbar_ext_point(PACK, AppBar, count = 1)]
pub struct AppBarEp;

/// Core implementation: draws the app bar directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppBar;

impl AppBar for CoreAppBar {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        mut ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::shell::views::shell::chrome_drawers::AppBarDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the app bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppBarEp);
    pack.adds(AppBarEp, || CoreAppBar);
}
