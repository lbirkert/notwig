//! Modal windows composition extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_point, teilbar_ext_trait,
};

use super::{DspLoadEp, HelpEp, NotificationsEp, ProjectPickerEp, RenderEp, SettingsEp, UI_PACK};
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

#[teilbar_ext_trait]
pub trait Windows {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_point(UI_PACK, Windows, count = 1)]
pub struct WindowsEp;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreWindows;

impl Windows for CoreWindows {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        cx.extension(SettingsEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(DspLoadEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(RenderEp).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(ProjectPickerEp)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(NotificationsEp)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(HelpEp).draw(cx, ui, ctx, doc, runtime)?;
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.defines(WindowsEp);
    pack.adds(WindowsEp, || std::sync::Arc::new(CoreWindows));
}
