//! Overlay extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait Overlays {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(Overlays)]
pub struct OverlaysKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreOverlays;

impl Overlays for CoreOverlays {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        _doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        if runtime.engine_crashed {
            ui.engine_crash_overlay(ctx);
        }
        if runtime.audio_device_lost {
            ui.audio_device_lost_overlay(ctx, runtime);
        }
        if let Some(progress) = ui.render_progress {
            ui.render_progress_overlay(ctx, progress);
        }
        ui.notification_overlay(ctx);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(OverlaysKey, || std::sync::Arc::new(CoreOverlays));
}
