//! MIDI editor extension.

use notwig_core::ProjectDoc;
use teilbar_ext::{ExtensionContext, ExtensionError, ExtensionPack, teilbar_ext_key};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;

pub trait MidiEditor {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError>;
}

#[teilbar_ext_key(MidiEditor)]
pub struct MidiEditorKey;

#[derive(Debug, Clone, Copy, Default)]
pub struct CoreMidiEditor;

impl MidiEditor for CoreMidiEditor {
    fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: &mut NotwigUi,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) -> Result<(), ExtensionError> {
        ui.midi_editor_panel(ctx, doc, runtime);
        Ok(())
    }
}

pub(super) fn load(pack: &mut ExtensionPack) {
    pack.adds(MidiEditorKey, || std::sync::Arc::new(CoreMidiEditor));
}
