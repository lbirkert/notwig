//! Format-agnostic plugin discovery and hosting.
//!
//! This crate owns the `PluginHost`/`HostAdapter` boundary, plugin scan cache,
//! format-agnostic descriptors and state, and native editor adapters. Format
//! crates live under `notwig-rack`; format-specific types stay behind the
//! adapters here.

#[cfg(any(
    feature = "vst3",
    feature = "vst2",
    feature = "au",
    feature = "au3",
    feature = "clap",
    feature = "lv2"
))]
mod adapters;
mod cache;
mod host;
mod native_editor;
#[cfg(any(
    feature = "vst3",
    feature = "vst2",
    feature = "au",
    feature = "au3",
    feature = "clap",
    feature = "lv2"
))]
mod rack;
mod types;

pub use cache::{PluginCache, ScanRecord};
pub use host::{HostAdapter, PluginHost, PluginProbe, UnavailableAdapter};
pub use native_editor::{
    NativePluginWindow, WindowBackend, WindowBackendPreference, WindowHost, WindowHostOptions,
};
pub use types::{
    PLUGIN_METADATA_PREFIX, PluginCapabilities, PluginDescriptor, PluginError, PluginFormat,
    PluginInstance, PluginMetadata, PluginState,
};
