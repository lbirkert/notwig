//! Status bar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::UiFrameState;
use egui::{Pos2, Rect, vec2};
use teilbar_ext::ExtensionPack;

/// Draws the status bar.
#[teilbar_ext::teilbar_ext_trait]
pub trait StatusBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the status bar. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, StatusBar, id = "notwig.status_bar", count = 1)]
pub struct StatusBarEp;

/// Default host implementation of the status bar.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreStatusBar;

impl StatusBar for CoreStatusBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.status_bar.clone());
        ::core::future::ready(()).await;
        if let Some(drawer) = drawer {
            drawer.draw(&mut ui);
        }
        Ok(ui)
    }
}

/// Registers the status bar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(StatusBarEp);
    pack.adds(StatusBarEp, || CoreStatusBar);
}
