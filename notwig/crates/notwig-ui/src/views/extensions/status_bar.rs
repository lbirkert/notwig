//! Status bar extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::UI_PACK;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait StatusBar {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, StatusBar, count = 1)]
pub struct StatusBarEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreStatusBar;

impl StatusBar for CoreStatusBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.status_bar(ctx, doc, runtime);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(StatusBarEp);
    pack.adds(StatusBarEp, || std::sync::Arc::new(CoreStatusBar));
}
