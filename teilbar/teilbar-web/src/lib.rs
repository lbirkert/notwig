//! Browser runtime for Teilbar extensions.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebError(String);

impl WebError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
    pub(crate) fn from_js(value: wasm_bindgen::JsValue) -> Self {
        Self(format!("{value:?}"))
    }
}

impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WebError {}

mod call_state;
mod glue;
mod instance;
mod pack;
mod runtime;

pub use runtime::{WebDevice, WebRuntime, WebRuntimeBuilder};

pub use pack::BrowserPack;
