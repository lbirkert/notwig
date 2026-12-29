//! Device editor extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::UI_PACK;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait DeviceEditor {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;

    fn draw_drag_preview(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;

    fn finish_drag(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, DeviceEditor, count = 1)]
pub struct DeviceEditorEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceEditor;

impl DeviceEditor for CoreDeviceEditor {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.device_panel(ctx, doc, runtime);
        Ok(())
    }

    fn draw_drag_preview(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.draw_device_drag_preview(ctx, doc);
        Ok(())
    }

    fn finish_drag(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        _runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.finish_device_drag(ctx, doc);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
    pack.adds(DeviceEditorEp, || std::sync::Arc::new(CoreDeviceEditor));
}
