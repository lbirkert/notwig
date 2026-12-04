#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
mod app_paths;
pub mod audio;
pub mod audio_config;
mod audio_input;
#[cfg(not(target_arch = "wasm32"))]
mod audio_worker;
#[doc(hidden)]
pub mod bundle_write;
pub mod clock;
pub mod edit_lowering;
mod engine_build;
#[cfg(not(target_arch = "wasm32"))]
pub mod engine_process;
mod extensions;
pub mod gui;
pub mod history;
pub mod logging;
#[cfg(not(target_arch = "wasm32"))]
pub mod loopback;
mod plugins;
mod recording;
mod shortcuts;
pub mod ui_builder_host;
pub mod ui_host;
pub mod ui_renderer;
pub mod ui_showcase;

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
pub fn probe_plugin_metadata(
    descriptor: &notwig_engine::plugins::PluginDescriptor,
) -> Result<notwig_engine::plugins::PluginMetadata, notwig_engine::plugins::PluginError> {
    plugins::new_plugin_host().probe_metadata(descriptor)
}
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod workspace;
