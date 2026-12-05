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
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError>;

    /// Processes one request as a task.
    fn process_task(
        &self,
        context: &crate::ExtensionContext<'_>,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        crate::Task::ready(self.process(context, payload))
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
