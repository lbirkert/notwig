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

/// Registers the app bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppBarEp);
}
