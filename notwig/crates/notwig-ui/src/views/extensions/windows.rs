//! Modal windows composition extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use super::{DspLoadKey, HelpKey, NotificationsKey, ProjectPickerKey, RenderKey, SettingsKey};
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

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

#[teilbar_ext_key(Windows)]
pub struct WindowsKey;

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
        cx.extension(SettingsKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(DspLoadKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(RenderKey).draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(ProjectPickerKey)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(NotificationsKey)
            .draw(cx, ui, ctx, doc, runtime)?;
        cx.extension(HelpKey).draw(cx, ui, ctx, doc, runtime)?;
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(WindowsKey, || std::sync::Arc::new(CoreWindows));
}
