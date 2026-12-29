//! Author-facing SDK for in-process Teilbar extensions.
//!
//! An extension implements host-defined traits and declares one
//! [`ExtensionPack`] pack. Packs register direct trait implementations, and
//! `ExtensionContext::extension` returns a borrowed reference to the trait, so
//! one extension calls another synchronously without RPC, serialization, or host
//! suspension.
//!
//! Teilbar defines no built-in extension points. A host defines its own
//! points and contract traits; this crate only provides the runtime and the
//! direct-interface machinery.

#![deny(unsafe_code)]

// Lets proc-macro expansions inside this crate refer to `::teilbar_ext`.
extern crate self as teilbar_ext;

pub mod catalog;
pub mod config;
pub mod context;
pub mod device;
pub mod extension;
pub mod extension_point;
pub mod lifecycle;
pub mod manifest;
pub mod pack;
pub mod registration;
pub mod rpc;
pub mod state;
pub mod status;

pub use catalog::{ExtensionCatalog, ExtensionRef, ExtensionsRef};
pub use config::{CONFIG_VERSION, ExtensionConfig};
pub use context::{ExtensionContext, ExtensionPlatform};
pub use device::{
    DeviceDescriptor, DeviceExtension, DeviceFactory, DeviceHandle, DeviceTable, SharedDevice,
    create_device, destroy_device, device, device_descriptor, device_types, register_device,
    with_device,
};
pub use extension::Extension;
pub use extension_point::{ExtensionPoint, extension_key_hash, extension_key_target};
pub use lifecycle::ExtensionPack;
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ManifestError, PACK_API_VERSION, PackEntryPoint, PackInclude,
    PackManifest, parse_source_manifest,
};
pub use pack::ExtensionPackConfig;
pub use registration::{
    ExtensionPointDescriptor, PackRegistrations, REGISTRATION_MANIFEST_VERSION, StateDescriptor,
    TypedInterfaceDescriptor,
};
pub use rpc::{ExtensionError, RegistrationError};
pub use serde;
pub use serde_json;
pub use state::{ExtensionState, StateMut, StateStore};
pub use status::{PackInfo, PackSettings, PackStatus};

#[cfg(feature = "macros")]
pub use teilbar_ext_macros::{
    teilbar_ext_key, teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

/// Prelude for extension authors.
pub mod prelude {
    pub use crate::{
        ExtensionCatalog, ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig,
        ExtensionPlatform, ExtensionPoint, ExtensionRef, ExtensionState, ExtensionsRef, StateMut,
        StateStore,
    };
    #[cfg(feature = "macros")]
    pub use teilbar_ext_macros::{
        teilbar_ext_key, teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
    };
}
