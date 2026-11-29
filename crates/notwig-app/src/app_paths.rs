//! Canonical per-user application directories.
//!
//! Preferences, extensions, project history, and logs live under one app
//! directory. The plugin scan cache is disposable and therefore stays in the
//! platform cache directory.

use std::path::PathBuf;

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

pub(crate) fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        home_dir().map(|home| home.join("Library/Application Support/notwig"))
    }
    #[cfg(target_os = "windows")]
    {
        env_path("APPDATA").map(|dir| dir.join("notwig"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env_path("XDG_CONFIG_HOME")
            .or_else(|| home_dir().map(|home| home.join(".config")))
            .map(|dir| dir.join("notwig"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    {
        home_dir().map(|home| home.join(".config/notwig"))
    }
}

pub(crate) fn cache_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        home_dir().map(|home| home.join("Library/Caches/notwig"))
    }
    #[cfg(target_os = "windows")]
    {
        env_path("LOCALAPPDATA").map(|dir| dir.join("notwig"))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        env_path("XDG_CACHE_HOME")
            .or_else(|| home_dir().map(|home| home.join(".cache")))
            .map(|dir| dir.join("notwig"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", unix)))]
    {
        home_dir().map(|home| home.join(".cache/notwig"))
    }
}

pub(crate) fn log_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("logs"))
}
