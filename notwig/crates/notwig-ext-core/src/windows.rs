//! Modal windows extension definition.

use crate::PACK;
use ::teilbar_ext::ExtensionPack;

/// Draws the modal windows and dialogs.
#[::teilbar_ext::teilbar_ext_trait]
pub trait Windows {
    async fn draw(
        &self,
        cx: &::teilbar_ext::ExtensionContext,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the modal windows. Exactly one implementation is active.
#[::teilbar_ext::teilbar_ext_point(PACK, Windows, count = 1)]
pub struct WindowsEp;

/// Core implementation: draws the windows directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreWindows;

impl Windows for CoreWindows {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::ExtensionContext,
        mut ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::shell::views::shell::chrome_drawers::WindowsDrawer::draw(&mut ui);
        Ok(ui)
    }
}

/// Registers the windows point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(WindowsEp);
    pack.adds(WindowsEp, || CoreWindows);
}
