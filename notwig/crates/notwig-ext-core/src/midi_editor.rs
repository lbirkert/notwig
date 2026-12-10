//! Midi editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the MIDI editor.
#[teilbar_ext::teilbar_ext_trait]
pub trait MidiEditor {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the MIDI editor. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, MidiEditor, id = "notwig.midi_editor", count = 0..=1)]
pub struct MidiEditorEp;

/// Registers the MIDI editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(MidiEditorEp);
}
