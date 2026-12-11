//! Left sidebar region extension definition.

use crate::PACK;
use crate::shell::regions::SidebarRegion;
use teilbar_ext::ExtensionPack;

/// Draws the sidebar through a guest-owned `UiBuilder`.
#[teilbar_ext::teilbar_ext_trait]
pub trait Sidebar {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Stable host point id for the sidebar.
#[teilbar_ext::teilbar_ext_point(PACK, Sidebar, count = 1)]
pub struct SidebarEp;

/// Core implementation: draws the sidebar directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSidebar;

impl Sidebar for CoreSidebar {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderSidebarRegion.draw(state, ui))
        })
    }
}

/// Registers the sidebar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SidebarEp);
    pack.adds(SidebarEp, || CoreSidebar);
}
