//! Top toolbar extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::UiFrameState;
use egui::{Pos2, Rect, vec2};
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
#[teilbar_ext::teilbar_ext_point(PACK, TopBar, id = "notwig.top_bar", count = 1)]
pub struct TopBarEp;

/// Default host implementation of the top toolbar.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreTopBar;

impl TopBar for CoreTopBar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.top_bar.clone());
        ::core::future::ready(()).await;
        if let Some(drawer) = drawer {
            drawer.draw(&mut ui);
        }
        Ok(ui)
    }
}

/// Registers the top toolbar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(TopBarEp);
    pack.adds(TopBarEp, || CoreTopBar);
}
