//! Extension bottom panel extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use teilbar::prelude::*;

/// Draws the extension bottom panel.
#[teilbar_ext_trait]
pub trait ExtensionBottomPanel {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the extension bottom panel. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, ExtensionBottomPanel, count = 1)]
pub struct ExtensionBottomPanelEp;

/// Core implementation: draws the extension bottom panel directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreExtensionBottomPanel;

impl ExtensionBottomPanel for CoreExtensionBottomPanel {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut ui = ui;
        let size = ui.available_size();
        let ui_state = cx.extension(crate::AppUiStateEp).get().await?;
        let mut app_state = crate::state::AppStateData::with_ui(ui_state);
        let result = {
            let state = &mut app_state;
            let Some(panel_id) = state.extension_bottom_panel.clone() else {
                return Ok(ui);
            };
            let theme = crate::shell::Theme::default();
            ui_scope!(ui.column(4.0, crate::shell::Padding::same(6.0)), {
                ui_scope!(ui.row(8.0, crate::shell::Padding::ZERO), {
                    ui.label_with_style(
                        "Extension Panel",
                        crate::shell::UiTextStyle {
                            font: crate::shell::UiFont::proportional(13.0),
                            color: theme.text,
                        },
                    );
                    if ui
                        .button_with_id("extension_bottom_panel.close", "Close")
                        .pressed()
                    {
                        state.close_extension_bottom_panel();
                    }
                });
                ui.guest_egui(
                    format!(
                        "{}{panel_id}",
                        crate::shell::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX
                    ),
                    egui::vec2(size.x - 12.0, (size.y - 44.0).max(1.0)),
                );
            });
            ui
        };
        cx.extension(crate::AppUiStateEp).set(app_state.ui).await?;
        Ok(result)
    }
}

/// Registers the extension bottom panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ExtensionBottomPanelEp);
    pack.adds(ExtensionBottomPanelEp, || CoreExtensionBottomPanel);
}
