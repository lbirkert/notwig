//! Left sidebar region extension definition.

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
#[teilbar_ext::teilbar_ext_point(PACK, Sidebar, id = "notwig.sidebar", count = 1)]
pub struct SidebarEp;

/// Default host implementation of the left sidebar.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreSidebar;

impl Sidebar for CoreSidebar {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the sidebar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SidebarEp);
    pack.adds(SidebarEp, || CoreSidebar);
}
