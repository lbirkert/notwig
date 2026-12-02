#[cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "au",
        feature = "au3",
        feature = "clap",
        feature = "lv2"
    )
))]
mod editor;

#[cfg(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "au",
        feature = "au3",
        feature = "clap",
        feature = "lv2"
    )
))]
pub use editor::NativePluginWindow;

#[cfg(not(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "au",
        feature = "au3",
        feature = "clap",
        feature = "lv2"
    )
)))]
mod stub;
#[cfg(not(all(
    any(target_os = "macos", target_os = "linux", target_os = "windows"),
    any(
        feature = "vst3",
        feature = "vst2",
        feature = "au",
        feature = "au3",
        feature = "clap",
        feature = "lv2"
    )
)))]
pub use stub::NativePluginWindow;

pub use notwig_rack_editor::{
    WindowBackend, WindowBackendPreference, WindowHost, WindowHostOptions,
};
