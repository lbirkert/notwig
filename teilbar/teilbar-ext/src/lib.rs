//! Author-facing SDK for Teilbar extensions.
//!
//! An extension implements host-defined traits, registers them during a
//! [`ExtensionBuilder`] load phase, optionally declares extension points in a
//! [`PreloadBuilder`] phase, and releases resources in an [`UnloadContext`]
//! phase. Each phase is annotated with `#[teilbar_ext(preload)]`,
//! `#[teilbar_ext(load)]`, or `#[teilbar_ext(unload)]`.
//!
//! Teilbar defines no built-in extension points. A host defines its own
//! points and contract traits; this crate only provides the runtime, the wire
//! protocol, and the typed-interface machinery.

#![deny(unsafe_code)]

// Lets proc-macro expansions inside this crate refer to `::teilbar_ext`.
extern crate self as teilbar_ext;

pub mod abi;

pub mod config;
pub mod extension;
pub mod extension_point;
pub mod index;
pub mod lifecycle;
pub mod manifest;
pub mod registration;
pub mod registry;
pub mod rpc;
pub mod runtime;
pub mod status;
pub mod target;
pub mod task;
#[cfg(feature = "ui")]
pub mod ui;

pub use abi::{ABI_VERSION, AbiStatus, MAX_OUTPUT_BYTES, pack_ptr_len, unpack_ptr_len};
pub use bitcode;
pub use config::{CONFIG_VERSION, ExtensionConfig};
pub use extension::Extension;
pub use extension_point::{Cardinality, ExtensionPoint};
pub use index::{ExtensionIndexEntry, ExtensionIndexUrl};
pub use lifecycle::{ExtensionBuilder, PreloadBuilder, UnloadContext};
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ExtensionEntryPoint, ExtensionInclude, ExtensionManifest,
    ManifestError,
};
pub use postcard;
pub use registration::{
    ExtensionPointDescriptor, ExtensionRegistrations, REGISTRATION_MANIFEST_VERSION,
    TypedInterfaceDescriptor,
};
pub use registry::{CoreExtensionRegistry, ExtensionContext, RegistryError};
pub use rpc::{
    ErasedExtensionInstance, ExtensionError, ExtensionInstance, ExtensionTrait, RegistrationError,
    RemoteTarget, RpcTransport, SharedRpcTransport,
};
pub use runtime::{RuntimeRequest, RuntimeResponse};
pub use serde;
pub use status::{ExtensionInfo, ExtensionSettings, ExtensionStatus};
pub use target::{self as targets, is_native, is_supported, is_wasm};
pub use task::{Cx, HostApi, HostCallRequest, HostCalls, LocalHostCalls, Task, TaskPoll, block_on};

#[cfg(feature = "macros")]
pub use teilbar_ext_macros::{teilbar_ext, teilbar_ext_impl, teilbar_ext_trait};

#[cfg(feature = "ui")]
pub use crate::ui::{
    PointerButton, Response, Sense, SurfaceStyle, TextState, TextWrapMode, Theme, UiAction,
    UiAssets, UiBuilder, UiColor, UiCursor, UiFont, UiFontAsset, UiFontFamilyAsset, UiInput,
    UiPainter, UiShape, UiStyle, UiTextStyle, WidgetInfo, WidgetType, ui_scope, update_assets,
    update_assets_bytes,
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
        Cx, ExtensionBuilder, ExtensionError, ExtensionPoint, ExtensionTrait, PreloadBuilder, Task,
        UnloadContext,
    };
    #[cfg(feature = "macros")]
    pub use teilbar_ext_macros::{teilbar_ext, teilbar_ext_impl, teilbar_ext_trait};
    #[cfg(feature = "ui")]
    pub use teilbar_ui::{
        PointerButton, Response, Sense, SurfaceStyle, TextWrapMode, Theme, UiAction, UiAssets,
        UiBuilder, UiColor, UiFont, UiInput, UiPainter, UiStyle, UiTextStyle, WidgetInfo,
        WidgetType, ui_scope, update_assets,
    };
}
