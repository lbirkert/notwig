//! Application bar extension definition.

use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

use crate::UiFrameState;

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
#[teilbar_ext::teilbar_ext_point(PACK, AppBar, id = "notwig.app_bar", count = 1)]
pub struct AppBarEp;

/// Default application bar, drawn from the host's published frame snapshot.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppBar;

impl AppBar for CoreAppBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.app_bar.clone());
        ::core::future::ready(()).await;
        if let Some(drawer) = drawer {
            drawer.draw(&mut ui);
        }
        Ok(ui)
    }
}

/// Registers the application bar point and its default implementation.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AppBarEp);
    pack.adds(AppBarEp, || CoreAppBar);
}
