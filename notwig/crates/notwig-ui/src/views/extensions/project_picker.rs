//! Project picker extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait ProjectPicker {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(ProjectPicker)]
pub struct ProjectPickerKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreProjectPicker;

impl ProjectPicker for CoreProjectPicker {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.project_picker_window(ctx, runtime);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(ProjectPickerKey, || std::sync::Arc::new(CoreProjectPicker));
}
