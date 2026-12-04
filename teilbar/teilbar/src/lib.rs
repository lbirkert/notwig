//! Host-side discovery, loading, and typed routing for Teilbar extensions.
//!
//! [`ExtensionHost`] scans a package directory, validates manifests, loads WASM
//! modules through `wasmtime`, and routes typed calls between packages. The
//! host owns no application points and no domain types.

#![deny(unsafe_code)]

mod archive;
mod call_state;
mod error;
pub mod scheduler;

#[cfg(feature = "native")]
mod abi;
#[cfg(feature = "native")]
mod compiled;
#[cfg(feature = "native")]
mod discovery;
#[cfg(feature = "native")]
mod host;
#[cfg(feature = "native")]
mod host_runtime;
#[cfg(feature = "native")]
mod install;
#[cfg(feature = "native")]
mod instance;
#[cfg(feature = "native")]
mod wire;

pub use archive::{
    ExtensionArchive, MAX_ARCHIVE_BYTES, read_archive, read_extension_files, validate_extension_id,
};
pub use error::ExtensionError;
pub use scheduler::{CallId, CallSink, Frame, HostExtension, TaskId, TaskPoll};
pub use teilbar_ext;
#[cfg(feature = "ui")]
pub use teilbar_ui;

#[cfg(feature = "native")]
pub use discovery::{DiscoveredExtension, discover};
#[cfg(feature = "native")]
pub use host::{ExtensionHost, HostConfig};
#[cfg(feature = "native")]
pub use install::{InstalledExtension, install_zip_bytes, install_zip_file, uninstall};

/// Alias used by host integrations for [`ExtensionError`].
pub type HostError = ExtensionError;
