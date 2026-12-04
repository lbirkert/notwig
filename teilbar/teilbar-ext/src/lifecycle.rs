//! Extension lifecycle phases and their author-facing builders.

use std::sync::{Arc, Mutex, OnceLock};

use crate::abi::AbiStatus;
use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;

static PRELOADED: Mutex<Option<Extension>> = Mutex::new(None);
static LOADED: OnceLock<Arc<Extension>> = OnceLock::new();

fn take_preloaded() -> Extension {
    PRELOADED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .unwrap_or_default()
}

/// Runs the preload phase once.
#[doc(hidden)]
pub fn run_preload(f: impl FnOnce(&mut PreloadBuilder)) -> Result<(), AbiStatus> {
    let mut slot = PRELOADED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if slot.is_some() || LOADED.get().is_some() {
        return Err(AbiStatus::Error);
    }
    let mut builder = PreloadBuilder::new();
    f(&mut builder);
    let extension = builder.into_extension();
    if extension.registration_error().is_some() {
        return Err(AbiStatus::Error);
    }
    *slot = Some(extension);
    Ok(())
}

/// Runs the load phase once, consuming declarations from preload.
#[doc(hidden)]
pub fn run_load(f: impl FnOnce(&mut ExtensionBuilder)) -> Result<(), AbiStatus> {
    let mut builder = ExtensionBuilder::from_extension(take_preloaded());
    f(&mut builder);
    let extension = builder.into_extension();
    if extension.registration_error().is_some() {
        return Err(AbiStatus::Error);
    }
    LOADED
        .set(extension.into_shared())
        .map_err(|_| AbiStatus::Error)
}

/// Ensures the load phase has run and returns the initialized runtime.
#[doc(hidden)]
pub fn ensure_loaded(f: impl FnOnce(&mut ExtensionBuilder)) -> &'static Extension {
    LOADED
        .get_or_init(|| {
            let mut builder = ExtensionBuilder::from_extension(take_preloaded());
            f(&mut builder);
            builder.into_extension().into_shared()
        })
        .as_ref()
}

/// Runs the unload phase.
#[doc(hidden)]
pub fn run_unload(f: impl FnOnce(&mut UnloadContext)) {
    let mut context = UnloadContext::new();
    f(&mut context);
}

/// Builder passed to `#[teilbar_ext(preload)]`.
pub struct PreloadBuilder {
    extension: Extension,
}

impl PreloadBuilder {
    /// Creates an empty preload builder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            extension: Extension::new(),
        }
    }

    /// Declares one extension point.
    pub fn register_extension_point<T: ?Sized>(&mut self, point: ExtensionPoint<T>) {
        self.extension.register_extension_point(point);
    }

    pub(crate) fn into_extension(self) -> Extension {
        self.extension
    }
}

impl Default for PreloadBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder passed to `#[teilbar_ext(load)]`.
pub struct ExtensionBuilder {
    extension: Extension,
}

impl ExtensionBuilder {
    /// Creates an empty load builder.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            extension: Extension::new(),
        }
    }

    pub(crate) fn from_extension(extension: Extension) -> Self {
        Self { extension }
    }

    pub(crate) fn into_extension(self) -> Extension {
        self.extension
    }

    /// Registers one typed implementation on `point`.
    pub fn register_extension<T, I>(
        &mut self,
        point: ExtensionPoint<T>,
        instance: I,
    ) -> Result<(), crate::RegistrationError>
    where
        T: crate::ExtensionTrait + ?Sized + 'static,
        I: crate::ExtensionInstance<T> + 'static,
    {
        self.extension.register_extension(point, instance)
    }

    /// Registers one typed implementation under an explicit stable id.
    pub fn register_extension_with_id<T, I>(
        &mut self,
        point: ExtensionPoint<T>,
        implementation_id: impl Into<String>,
        instance: I,
    ) -> Result<(), crate::RegistrationError>
    where
        T: crate::ExtensionTrait + ?Sized + 'static,
        I: crate::ExtensionInstance<T> + 'static,
    {
        self.extension
            .register_extension_with_id(point, implementation_id, instance)
    }

    /// Installs the host call interface used by guest tasks.
    pub fn set_host_calls(&mut self, calls: std::sync::Arc<dyn crate::HostCalls>) {
        self.extension.set_host_calls(calls);
    }
}

impl Default for ExtensionBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Context passed to `#[teilbar_ext(unload)]`.
pub struct UnloadContext {
    _private: (),
}

impl UnloadContext {
    /// Creates an unload context.
    #[must_use]
    pub const fn new() -> Self {
        Self { _private: () }
    }
}

impl Default for UnloadContext {
    fn default() -> Self {
        Self::new()
    }
}
