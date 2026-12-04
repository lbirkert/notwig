//! UI re-exports for extension authors.

#[cfg(feature = "ui")]
pub use teilbar_ui::{
    Response, SurfaceStyle, TextState, Theme, UiAction, UiAssets, UiBuilder, UiColor, UiCursor,
    UiFont, UiFontAsset, UiFontFamilyAsset, UiInput, UiShape, UiTextStyle, WidgetInfo, WidgetType,
    ui_scope, update_assets,
};

#[cfg(feature = "panel")]
pub use teilbar_ui::panel::{
    PanelAction, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh, PanelModifiers,
    PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions, PanelVertex,
};

use crate::rpc::ExtensionError;

/// Decodes and applies one `update_assets` ABI payload.
#[cfg(feature = "ui")]
pub fn update_assets_bytes(bytes: &[u8]) -> Result<(), ExtensionError> {
    let assets = bitcode::deserialize::<UiAssets>(bytes)
        .map_err(|error| ExtensionError::new(format!("decode UI assets: {error}")))?;
    update_assets(assets);
    Ok(())
}
