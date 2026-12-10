//! Arranger region extension definition.

use teilbar_ext::ExtensionPack;

/// Draws the arranger through a guest-owned `UiBuilder`.
#[teilbar_ext::teilbar_ext_trait]
pub trait Arranger {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the arranger.
#[teilbar_ext::teilbar_ext_point(PACK, Arranger, id = "notwig.arranger", count = 1)]
pub struct ArrangerEp;

/// Default host implementation of the arranger.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreArranger;

impl Arranger for CoreArranger {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the arranger point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ArrangerEp);
    pack.adds(ArrangerEp, || CoreArranger);
}
