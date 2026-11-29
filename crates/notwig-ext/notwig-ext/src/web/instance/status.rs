//! Browser JS error conversion.

use wasm_bindgen::JsValue;

use crate::error::ExtensionError;

pub(super) fn js_error(value: JsValue) -> ExtensionError {
    ExtensionError::Wasm(value.as_string().unwrap_or_else(|| format!("{value:?}")))
}
