//! Audio editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the audio editor.
#[teilbar_ext::teilbar_ext_trait]
pub trait AudioEditor {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the audio editor. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, AudioEditor, id = "notwig.audio_editor", count = 1)]
pub struct AudioEditorEp;

/// Default host implementation of the audio editor.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAudioEditor;

impl AudioEditor for CoreAudioEditor {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        mut ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        let drawer = cx
            .state::<crate::PaneDrawers>()
            .and_then(|drawers| drawers.audio_editor.clone());
        ::core::future::ready(()).await;
        Ok(match drawer {
            Some(drawer) => {
                drawer.draw(&mut ui);
                ui
            }
            None => ui,
        })
    }
}

/// Registers the audio editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AudioEditorEp);
    pack.adds(AudioEditorEp, || CoreAudioEditor);
}
