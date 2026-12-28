//! Extension runtime for Teilbar.
//!
//! [`Runtime`] loads in-process extension packs into one direct typed catalog.
//! Extensions call each other synchronously and share host-owned state.

#![deny(unsafe_code)]

mod error;
mod runtime;

pub use error::ExtensionError;
pub use runtime::{ExtensionInfo, ExtensionKey, Runtime, RuntimeBuilder, RuntimeConfig};
pub use teilbar_ext;

/// Common types, traits and macros for extension authors and hosts.
pub mod prelude {
    pub use teilbar_ext::prelude::*;

    pub use crate::ExtensionError as HostExtensionError;
    pub use crate::{ExtensionInfo, ExtensionKey, Runtime, RuntimeBuilder, RuntimeConfig};
}
