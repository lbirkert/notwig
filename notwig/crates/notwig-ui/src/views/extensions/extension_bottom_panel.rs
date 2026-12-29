//! Extension bottom panel.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::UI_PACK;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait ExtensionBottomPanel {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, ExtensionBottomPanel, count = 1)]
pub struct ExtensionBottomPanelEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreExtensionBottomPanel;

impl ExtensionBottomPanel for CoreExtensionBottomPanel {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if let Some(panel_id) = ui.extension_bottom_panel.clone() {
            ui.extension_bottom_panel_panel(ctx, doc, runtime, &panel_id);
        }
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(ExtensionBottomPanelEp);
    pack.adds(ExtensionBottomPanelEp, || {
        std::sync::Arc::new(CoreExtensionBottomPanel)
    });
}
