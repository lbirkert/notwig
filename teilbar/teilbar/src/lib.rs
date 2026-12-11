//! Extension runtime for Teilbar.
//!
//! [`Runtime`] loads WASM modules, native shared objects, and in-process packs
//! into one typed routing table. The runtime has no container format; ZIP
//! discovery and installation live in the opt-in `teilbar-container` crate.

#![deny(unsafe_code)]

mod call_state;
#[cfg(feature = "native")]
mod context;
#[cfg(feature = "native")]
mod entrypoint;
mod error;
pub mod scheduler;

#[cfg(feature = "native")]
mod abi;
#[cfg(feature = "native")]
mod compiled;
#[cfg(feature = "native")]
mod device;
#[cfg(feature = "native")]
mod instance;
#[cfg(feature = "native")]
mod runtime;
#[cfg(feature = "native")]
mod runtime_bridge;
#[cfg(feature = "native")]
mod wire;

pub use error::ExtensionError;
pub use scheduler::{CallId, CallSink, Frame, RuntimeExtension, TaskId, TaskPoll};
pub use teilbar_ext;
#[cfg(feature = "ui")]
pub use teilbar_ui;

#[cfg(feature = "native")]
pub use compiled::ExtensionInfo;
#[cfg(feature = "native")]
pub use runtime::{Runtime, RuntimeBuilder, RuntimeConfig};
pub use scheduler::ExtensionKey;

/// Common types, traits and macros for extension authors and hosts.
///
/// This is the single import to reach for in Teilbar code. It re-exports the
/// extension prelude (including the vendored `teilbar-ui` types when the `ui`
/// feature is enabled) plus the host runtime types.
pub mod prelude {
    pub use teilbar_ext::prelude::*;

    pub use crate::ExtensionError as HostExtensionError;
    pub use crate::scheduler::ExtensionKey;
    #[cfg(feature = "ui")]
    pub use crate::teilbar_ui;
    #[cfg(feature = "ui")]
    pub use crate::teilbar_ui::prelude::*;
    #[cfg(feature = "native")]
    pub use crate::{ExtensionInfo, Runtime, RuntimeBuilder, RuntimeConfig};
}
