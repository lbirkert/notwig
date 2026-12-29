//! Render window extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::UI_PACK;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait Render {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, Render, count = 1)]
pub struct RenderEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreRender;

impl Render for CoreRender {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.render_open {
            ui.render_window(ctx, doc);
        }
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(RenderEp);
    pack.adds(RenderEp, || std::sync::Arc::new(CoreRender));
}
