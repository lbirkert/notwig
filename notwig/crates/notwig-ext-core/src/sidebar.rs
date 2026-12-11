//! Left sidebar region extension definition.

use crate::PACK;

use teilbar::prelude::*;

/// Draws the sidebar through a guest-owned `UiBuilder`.
#[teilbar_ext_trait]
pub trait Sidebar {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Stable host point id for the sidebar.
#[teilbar_ext_point(PACK, Sidebar, count = 1)]
pub struct SidebarEp;

/// Core implementation: draws the sidebar directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSidebar;

impl Sidebar for CoreSidebar {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(crate::info::region::BuilderSidebarRegion.draw(state, ui)))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the sidebar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SidebarEp);
    pack.adds(SidebarEp, || CoreSidebar);
}
