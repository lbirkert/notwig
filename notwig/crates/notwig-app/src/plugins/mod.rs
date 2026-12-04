#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{PluginCatalog, new_plugin_host, plugin_entries};
#[cfg(target_arch = "wasm32")]
pub(crate) use web::{PluginCatalog, new_plugin_host, plugin_entries};

const PLUGIN_TYPE_PREFIXES: [&str; 6] = ["vst3.", "vst2.", "au.", "au3.", "clap.", "lv2."];

/// Whether `type_id` refers to a hosted plugin rather than a stock or
/// extension device.
pub(crate) fn is_plugin_type_id(type_id: &str) -> bool {
    PLUGIN_TYPE_PREFIXES
        .iter()
        .any(|prefix| type_id.starts_with(prefix))
}
