//! Help window extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::UI_PACK;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait Help {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, Help, count = 1)]
pub struct HelpEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreHelp;

impl Help for CoreHelp {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.show_help {
            ui.help_window(ctx);
        }
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(HelpEp);
    pack.adds(HelpEp, || std::sync::Arc::new(CoreHelp));
}
