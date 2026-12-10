//! Project picker extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use teilbar_ext::ExtensionPack;

/// Draws the project picker.
#[teilbar_ext::teilbar_ext_trait]
pub trait ProjectPicker {
    async fn draw(
        &self,
        cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError>;
}

/// Point for the project picker. At most one implementation; none means use the host default.
#[teilbar_ext::teilbar_ext_point(PACK, ProjectPicker, id = "notwig.project_picker", count = 1)]
pub struct ProjectPickerEp;

/// Default host implementation of the project picker.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreProjectPicker;

impl ProjectPicker for CoreProjectPicker {
    async fn draw(
        &self,
        _cx: &::teilbar_ext::Cx,
        ui: teilbar_ui::UiBuilder,
    ) -> Result<teilbar_ui::UiBuilder, ::teilbar_ext::ExtensionError> {
        ::core::future::ready(()).await;
        Ok(ui)
    }
}

/// Registers the project picker point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(ProjectPickerEp);
    pack.adds(ProjectPickerEp, || CoreProjectPicker);
}
