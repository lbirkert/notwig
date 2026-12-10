//! Render window extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the render window.
#[teilbar_ext::teilbar_ext_trait]
pub trait Render {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the render window. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, Render, id = "notwig.render", count = 1)]
pub struct RenderEp;

/// Default host implementation of the render window.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRender;

impl Render for CoreRender {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the render window point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(RenderEp);
    pack.adds(RenderEp, || CoreRender);
}
