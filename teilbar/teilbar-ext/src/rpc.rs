//! Shared wire types for generated typed extension interfaces.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Recoverable extension/RPC failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct ExtensionError {
    /// Human-readable failure reason.
    pub message: String,
}

impl ExtensionError {
    /// Creates an error from a message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<String> for ExtensionError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for ExtensionError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

/// Stable target for a generated implementation handle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteTarget {
    /// Stable implementation id.
    pub implementation_id: String,
    /// Registry generation captured by the handle.
    pub generation: u64,
}

impl RemoteTarget {
    /// Creates a remote target.
    #[must_use]
    pub fn new(implementation_id: impl Into<String>, generation: u64) -> Self {
        Self {
            implementation_id: implementation_id.into(),
            generation,
        }
    }
}

/// Transport used by generated handles to invoke an implementation.
pub trait RpcTransport: Send + Sync {
    /// Invokes one interface method with a bitcode payload.
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError>;

    /// Resolves the active targets of a point.
    ///
    /// In-process and host transports override this; legacy transports report
    /// that target resolution is unsupported.
    fn targets(
        &self,
        _point_id: &str,
        _trait_hash: u64,
        _abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        Err(ExtensionError::new(
            "target resolution is not supported by this transport",
        ))
    }

    /// Invokes one method as a task. The default wraps the synchronous call.
    fn invoke_task(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        crate::Task::ready(self.invoke(target, trait_hash, abi_version, method, payload))
    }
}

/// Convenience alias used by generated handles.
pub type SharedRpcTransport = Arc<dyn RpcTransport>;

/// Base trait for generated extension interfaces.
///
/// Implemented for `dyn Trait` by `#[teilbar_ext_trait]`. `HASH` is derived from
/// the canonical method signatures; `ABI_VERSION` is the current SDK ABI.
pub trait ExtensionTrait {
    /// Generated handle proxy for this interface.
    type Handle;

    /// Structural hash of the interface method signatures.
    const HASH: u64;

    /// ABI version compiled into this interface.
    const ABI_VERSION: u32;

    /// Creates a handle that schedules calls through `transport`.
    fn create_handle(transport: SharedRpcTransport, target: RemoteTarget) -> Self::Handle;
}

/// Callable implementation registered on a typed extension point.
///
/// The generic parameter is the extension trait object, for example
/// `dyn Echo`. Implementations take `&self` so the runtime can re-enter the
/// same instance while an outbound call is waiting.
pub trait ExtensionInstance<T: ExtensionTrait + ?Sized + 'static>: Send + Sync + Sized {
    /// Wraps this instance for storage in the guest runtime.
    ///
    /// UI implementations override this to own their egui context and mutable
    /// state; data implementations use the default erased wrapper.
    fn into_erased(self) -> Box<dyn ErasedExtensionInstance>
    where
        Self: 'static,
    {
        Box::new(RegisteredInstance::<T, Self> {
            instance: Arc::new(self),
            _marker: std::marker::PhantomData,
        })
    }

    /// Processes one bitcode-encoded method request.
    fn process(
        &self,
        _context: &crate::ExtensionContext<'_>,
        _method: &str,
        _payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        Err(ExtensionError::new(
            "extension instance does not implement process",
        ))
    }

    /// Processes one request as a task.
    ///
    /// The default wraps the synchronous implementation. Async interfaces
    /// override this through `#[teilbar_ext_impl]`.
    fn process_task(
        self: Arc<Self>,
        context: &crate::ExtensionContext<'_>,
        method: &str,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        crate::Task::ready(self.process(context, method, payload))
    }
}

/// Type-erased registered typed instance used by the guest runtime.
pub trait ErasedExtensionInstance: Send + Sync {
    /// Structural hash of the interface compiled into the registered instance.
    fn hash(&self) -> u64;

    /// ABI version compiled into the registered instance.
    fn abi_version(&self) -> u32;

    /// Processes one bitcode-encoded method request.
    fn process(
        &self,
        context: &crate::ExtensionContext<'_>,
        method: &str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError>;

    /// Processes one request as a task.
    fn process_task(
        &self,
        context: &crate::ExtensionContext<'_>,
        method: &str,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        crate::Task::ready(self.process(context, method, payload))
    }
}

struct RegisteredInstance<T: ExtensionTrait + ?Sized + 'static, I: ExtensionInstance<T>> {
    instance: Arc<I>,
    _marker: std::marker::PhantomData<fn() -> T>,
}

impl<T: ExtensionTrait + ?Sized + 'static, I: ExtensionInstance<T>> ErasedExtensionInstance
    for RegisteredInstance<T, I>
{
    fn hash(&self) -> u64 {
        T::HASH
    }

    fn abi_version(&self) -> u32 {
        T::ABI_VERSION
    }

    fn process(
        &self,
        context: &crate::ExtensionContext<'_>,
        method: &str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        self.instance.process(context, method, payload)
    }

    fn process_task(
        &self,
        context: &crate::ExtensionContext<'_>,
        method: &str,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        Arc::clone(&self.instance).process_task(context, method, payload)
    }
}

/// Failure returned when a registration is incompatible with its point.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct RegistrationError {
    /// Human-readable failure reason.
    pub message: String,
}

impl RegistrationError {
    /// Creates a registration error.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
