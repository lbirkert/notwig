//! Automation editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;
use crate::shell::regions::AutomationEditorRegion;
use teilbar_ext::ExtensionPack;

/// Draws the automation editor.
#[teilbar_ext::teilbar_ext_trait]
pub trait AutomationEditor {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the automation editor. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, AutomationEditor, count = 1)]
pub struct AutomationEditorEp;

/// Core implementation: draws the automation editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAutomationEditor;

impl AutomationEditor for CoreAutomationEditor {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: ::teilbar_ui::UiBuilder,
    ) -> Result<::teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        crate::draw_with_core_state(ui, |state, ui| {
            crate::block_on(crate::shell::BuilderAutomationEditorRegion.draw(state, ui))
        })
    }
}

/// Registers the automation editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AutomationEditorEp);
    pack.adds(AutomationEditorEp, || CoreAutomationEditor);
}
