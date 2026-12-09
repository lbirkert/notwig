//! Root app UI contract and builder re-exports.

use crate::extension_point::ExtensionPoint;
use crate::rpc::ExtensionError;

pub use notwig_ui::ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, WidgetInfo, WidgetType, update_assets,
};
pub use notwig_ui::ui_layout::UiShape;

/// Root application UI contract.
pub const EP_NOTWIG_APP: ExtensionPoint<dyn AppExtension> =
    ExtensionPoint::typed_single("notwig.app");

/// The root application shell draw contract.
#[notwig_ext_api::notwig_ext_trait]
pub trait AppExtension {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}

/// Decodes and applies one `update_assets` ABI payload.
pub fn update_assets_bytes(bytes: &[u8]) -> Result<(), ExtensionError> {
    let assets = bitcode::deserialize::<UiAssets>(bytes)
        .map_err(|error| ExtensionError::new(format!("decode UI assets: {error}")))?;
    update_assets(assets);
    Ok(())
}
