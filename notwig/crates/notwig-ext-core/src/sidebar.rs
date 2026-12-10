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
#[teilbar_ext::teilbar_ext_point(PACK, Sidebar, id = "notwig.sidebar", count = 0..=1)]
pub struct SidebarEp;

/// Registers the sidebar point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(SidebarEp);
}
