//! Midi editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::regions::MidiEditorBottomPanelRegion;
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
#[teilbar_ext::teilbar_ext_point(PACK, MidiEditor, count = 1)]
pub struct MidiEditorEp;

/// Core implementation: draws the midi editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreMidiEditor;

impl MidiEditor for CoreMidiEditor {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderMidiEditorRegion::default().draw(state, ui))
        })
    }
}

/// Registers the midi editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(MidiEditorEp);
    pack.adds(MidiEditorEp, || CoreMidiEditor);
}
