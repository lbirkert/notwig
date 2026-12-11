//! Automation editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;

use teilbar::prelude::*;

/// Draws the automation editor.
#[teilbar_ext_trait]
pub trait AutomationEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the automation editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, AutomationEditor, count = 1)]
pub struct AutomationEditorEp;

/// Core implementation: draws the automation editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAutomationEditor;

impl AutomationEditor for CoreAutomationEditor {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let mut slot = Some(ui);
        let drawn = crate::core_ui_state::<crate::shell::CoreUiState<'_>, _>(|state| {
            let ui = slot.take().expect("ui already taken");
            Some(Ok(
                crate::automation::region::BuilderAutomationEditorRegion.draw(state, ui)
            ))
        });
        drawn
            .flatten()
            .unwrap_or_else(|| Ok(slot.take().expect("ui was not taken")))
    }
}

/// Registers the automation editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AutomationEditorEp);
    pack.adds(AutomationEditorEp, || CoreAutomationEditor);
}
