//! Top toolbar extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait TopBar {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(TopBar)]
pub struct TopBarKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreTopBar;

impl TopBar for CoreTopBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.top_bar(ctx, doc, runtime);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(TopBarKey, || std::sync::Arc::new(CoreTopBar));
}
