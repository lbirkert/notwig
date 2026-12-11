//! Arranger region extension definition.

use crate::PACK;
use crate::shell::regions::ArrangerRegion;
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
#[teilbar_ext::teilbar_ext_point(PACK, Arranger, count = 1)]
pub struct ArrangerEp;

/// Core implementation: draws the arranger directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreArranger;

impl Arranger for CoreArranger {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderArrangerRegion::default().draw(state, ui))
        })
    }
}

/// Registers the arranger point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ArrangerEp);
    pack.adds(ArrangerEp, || CoreArranger);
}
