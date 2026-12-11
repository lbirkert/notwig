//! Arranger region extension definition.

use crate::PACK;

pub(crate) mod region;
use teilbar::prelude::*;

/// Draws the arranger through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Arranger {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the arranger.
#[teilbar_ext_point(PACK, Arranger, count = 1)]
pub struct ArrangerEp;

/// Core implementation: draws the arranger directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreArranger;

impl Arranger for CoreArranger {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(region::BuilderArrangerRegion::default().draw(state, ui)))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the arranger point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ArrangerEp);
    pack.adds(ArrangerEp, || CoreArranger);
}

pub(crate) mod edit;
