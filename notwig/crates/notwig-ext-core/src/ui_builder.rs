//! `UiBuilder` re-exports and host asset payload handling.

pub use notwig_ui::ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, WidgetInfo, WidgetType, update_assets,
};
pub use notwig_ui::ui_layout::UiShape;

use crate::ExtensionError;

/// Decodes and applies one host asset payload.
pub fn update_assets_bytes(bytes: &[u8]) -> Result<(), ExtensionError> {
    let assets = bitcode::deserialize::<UiAssets>(bytes)
        .map_err(|error| ExtensionError::new(format!("decode UI assets: {error}")))?;
    update_assets(assets);
    Ok(())
}
