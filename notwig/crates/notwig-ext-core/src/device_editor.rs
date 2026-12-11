//! Device editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::PACK;

pub(crate) mod region;
use teilbar::prelude::*;

/// Draws the device editor.
#[teilbar_ext_trait]
pub trait DeviceEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the device editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, DeviceEditor, count = 1)]
pub struct DeviceEditorEp;

/// Core implementation: draws the device editor directly with
/// the frame's scoped `CoreUiState`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreDeviceEditor;

impl DeviceEditor for CoreDeviceEditor {
    async fn draw(
        &self,
        _cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        crate::draw_with_core_state(ui, |state, ui| {
            Ok(region::BuilderDeviceEditorRegion.draw(state, ui))
        })
    }
}

/// Registers the device editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DeviceEditorEp);
    pack.adds(DeviceEditorEp, || CoreDeviceEditor);
}

pub(crate) mod browser;
pub(crate) mod extension;
pub(crate) mod panel_render;
pub(crate) mod renderer;

pub(crate) use browser::DeviceBrowserState;
pub(crate) use extension::theme_snapshot;
