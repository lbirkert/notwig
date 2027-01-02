//! Arranger extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::theme;

pub trait Arranger {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(Arranger)]
pub struct ArrangerKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreArranger;

impl Arranger for CoreArranger {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        notwig_ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| notwig_ui.arranger_view(ui, doc, runtime));
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(ArrangerKey, || std::sync::Arc::new(CoreArranger));
}
