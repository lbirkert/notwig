//! Extension bottom panel extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar_ext::ExtensionPack;

/// Draws the extension bottom panel.
#[teilbar_ext::teilbar_ext_trait]
pub trait ExtensionBottomPanel {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the extension bottom panel. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, ExtensionBottomPanel, count = 1)]
pub struct ExtensionBottomPanelEp;

/// Core implementation: draws the extension bottom panel directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreExtensionBottomPanel;

impl ExtensionBottomPanel for CoreExtensionBottomPanel {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        mut ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let Some(panel_id) = state.ui.extension_bottom_panel.clone() else {
                return;
            };
            let theme = crate::shell::Theme::default();
            let width = ui.available_size().x;
            let height = state.ui.extension_panel_height.max(120.0);
            let mut panel = ui.child_sized(egui::vec2(width, height));
            let mut column = panel.column(4.0, crate::shell::Padding::same(6.0));
            let mut header = column.row(8.0, crate::shell::Padding::ZERO);
            header.label_with_style(
                "Extension Panel",
                crate::shell::UiTextStyle {
                    font: crate::shell::UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            if header
                .button_with_id("extension_bottom_panel.close", "Close")
                .pressed()
            {
                state.ui.close_extension_bottom_panel();
            }
            column.add(header);
            column.guest_egui(
                format!(
                    "{}{panel_id}",
                    crate::shell::views::bottom_panel::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX
                ),
                egui::vec2(width - 12.0, (height - 44.0).max(1.0)),
            );
            panel.add(column);
            ui.add(panel);
        });
        Ok(ui)
    }
}

/// Registers the extension bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ExtensionBottomPanelEp);
    pack.adds(ExtensionBottomPanelEp, || CoreExtensionBottomPanel);
}
