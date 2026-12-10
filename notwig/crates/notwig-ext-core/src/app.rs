//! Root application shell extension definition.

use teilbar_ext::ExtensionPack;

/// Draws the app shell through a guest-owned `UiBuilder`.
#[teilbar_ext::teilbar_ext_trait]
pub trait App {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the app shell.
#[teilbar_ext::teilbar_ext_point(PACK, App, id = "notwig.app", count = 0..=1)]
pub struct AppEp;

/// Registers the app shell point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppEp);
}
