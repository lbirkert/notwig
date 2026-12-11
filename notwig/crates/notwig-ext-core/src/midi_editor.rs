//! Midi editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;

pub(crate) mod region;
use teilbar::prelude::*;

/// Draws the MIDI editor.
#[teilbar_ext_trait]
pub trait MidiEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the MIDI editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, MidiEditor, count = 1)]
pub struct MidiEditorEp;

/// Core implementation: draws the midi editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreMidiEditor;

impl MidiEditor for CoreMidiEditor {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(
                region::BuilderMidiEditorRegion::default().draw(state, ui)
            ))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the midi editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(MidiEditorEp);
    pack.adds(MidiEditorEp, || CoreMidiEditor);
}

pub(crate) mod geometry;
pub(crate) mod model;
pub(crate) mod panel;
pub(crate) mod state;

pub use state::MidiEditorState;
