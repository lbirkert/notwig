//! DSP load window extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait DspLoad {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(DspLoad)]
pub struct DspLoadKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDspLoad;

impl DspLoad for CoreDspLoad {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if ui.dsp_open {
            ui.dsp_window(ctx, runtime);
        }
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(DspLoadKey, || std::sync::Arc::new(CoreDspLoad));
}
