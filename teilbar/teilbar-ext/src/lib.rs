//! Author-facing SDK for Teilbar extensions.
//!
//! An extension implements host-defined traits and declares one
//! [`ExtensionPack`] pack. `#[teilbar_ext_pack]` runs that declaration
//! once, records point definitions, factories, `set` claims, and unload
//! callbacks, then replays them across the three ABI phases.
//!
//! Teilbar defines no built-in extension points. A host defines its own
//! points and contract traits; this crate only provides the runtime, the wire
//! protocol, and the typed-interface machinery.

#![deny(unsafe_code)]

// Lets proc-macro expansions inside this crate refer to `::teilbar_ext`.
extern crate self as teilbar_ext;

pub mod abi;
pub mod cache;

pub mod config;
pub mod device;
pub mod extension;
pub mod extension_point;
pub mod lifecycle;
pub mod manifest;
pub mod message;
pub mod pack;
pub mod registration;
pub mod registry;
pub mod rpc;
pub mod runtime;
pub mod scoped;
pub mod state;
pub mod status;
pub mod target;
pub mod task;
#[cfg(feature = "ui")]
pub mod ui;

pub use abi::{
    ABI_VERSION, AbiStatus, MAX_OUTPUT_BYTES, MAX_SAMPLES, pack_ptr_len, unpack_ptr_len,
};
pub use bitcode;
pub use cache::ExtensionCache;
pub use config::{CONFIG_VERSION, ExtensionConfig};
pub use device::{
    DeviceDescriptor, DeviceExtension, DeviceFactory, DeviceHandle, DeviceTable, SharedDevice,
    create_device, destroy_device, device, device_descriptor, device_types, register_device,
    with_device,
};
pub use extension::Extension;
pub use extension_point::{ExtensionPoint, extension_key_hash, extension_key_target};
pub use lifecycle::{ExtensionPack, UnloadContext};
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ManifestError, PackEntryPoint, PackInclude, PackManifest,
    parse_source_manifest,
};
pub use message::{Message, MessageBus, MessageKey};
pub use pack::ExtensionPackConfig;
pub use postcard;
pub use registration::{
    ExtensionPointDescriptor, PackRegistrations, REGISTRATION_MANIFEST_VERSION,
    TypedInterfaceDescriptor,
};
pub use registry::{CoreExtensionRegistry, RegistryContext, RegistryError};
pub use rpc::{
    ErasedExtensionInstance, ExtensionError, RegistrationError, RemoteTarget, RpcTransport,
    SharedRpcTransport,
};
pub use runtime::{RuntimeRequest, RuntimeResponse};
pub use scoped::Scoped;
pub use serde;
pub use serde_json;
pub use state::SharedState;
pub use status::{PackInfo, PackSettings, PackStatus};
pub use target::{self as targets, is_native, is_supported, is_wasm};
pub use task::{
    ExtensionCallEntry, ExtensionCallTrace, ExtensionContext, ExtensionPlatform, LocalRuntimeCalls,
    RuntimeApi, RuntimeCallRequest, RuntimeCalls, Task, TaskPoll, block_on,
};

#[cfg(feature = "macros")]
pub use teilbar_ext_macros::{
    Message, teilbar_ext_key, teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

#[cfg(feature = "ui")]
pub use crate::ui::{
    PointerButton, Response, Sense, SurfaceStyle, TextState, TextWrapMode, Theme, UiAction,
    UiAssets, UiBuilder, UiColor, UiCursor, UiFont, UiFontAsset, UiFontFamilyAsset, UiInput,
    UiPainter, UiShape, UiStyle, UiTextStyle, Widget, WidgetInfo, WidgetType, ui_scope,
    update_assets, update_assets_bytes,
};

/// No-op UI asset update for data-only guests.
#[cfg(not(feature = "ui"))]
pub fn update_assets_bytes(_bytes: &[u8]) -> Result<(), crate::rpc::ExtensionError> {
    Ok(())
}

#[cfg(feature = "panel")]
pub use crate::ui::{
    PanelAction, PanelEvent, PanelFrame, PanelImage, PanelInput, PanelMesh, PanelModifiers,
    PanelPointerButton, PanelPrimitive, PanelTextureDelta, PanelTextureOptions, PanelVertex,
};

/// Prelude for extension authors.
pub mod prelude {
    pub use crate::{
        ExtensionCallEntry, ExtensionCallTrace, ExtensionContext, ExtensionError, ExtensionPack,
        ExtensionPackConfig, ExtensionPlatform, ExtensionPoint, Message, MessageBus, MessageKey,
        SharedState, Task, UnloadContext,
    };
    #[cfg(feature = "macros")]
    pub use teilbar_ext_macros::{
        teilbar_ext_key, teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
    };
    #[cfg(feature = "ui")]
    pub use teilbar_ui::{
        PointerButton, Response, Sense, SurfaceStyle, TextWrapMode, Theme, UiAction, UiAssets,
        UiBuilder, UiColor, UiFont, UiInput, UiPainter, UiStyle, UiTextStyle, WidgetInfo,
        WidgetType, ui_scope, update_assets,
    };
}
