//! Application bar extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait AppBar {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(AppBar)]
pub struct AppBarKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAppBar;

impl AppBar for CoreAppBar {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        _ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        NotwigUi::app_bar(ctx, doc, runtime);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(AppBarKey, || std::sync::Arc::new(CoreAppBar));
}
