//! Wire types for calls queued on an extension runtime.
//!
//! Generated handles start a child task on the caller runtime. The task runtime
//! routes a [`RuntimeRequest`] to the target implementation and returns one
//! [`RuntimeResponse`] through the task reply.

use serde::{Deserialize, Serialize};

use crate::rpc::{ExtensionError, RemoteTarget};

/// One queued call into an extension runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeRequest {
    /// Implementation the call targets.
    pub target: RemoteTarget,
    /// Structural hash of the target interface.
    pub trait_hash: u64,
    /// ABI version compiled into the caller's interface.
    pub abi_version: u32,
    /// Stable method id.
    pub method: String,
    /// Bitcode-encoded request payload.
    pub payload: Vec<u8>,
}

impl Default for RuntimeRequest {
    fn default() -> Self {
        Self {
            target: RemoteTarget::new(String::new(), 0),
            trait_hash: 0,
            abi_version: 0,
            method: String::new(),
            payload: Vec::new(),
        }
    }
}

/// Result of one queued runtime call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeResponse {
    /// Encoded response payload.
    Ok(Vec<u8>),
    /// Recoverable failure raised by the implementation or the runtime.
    Err(ExtensionError),
}

impl RuntimeResponse {
    /// Converts into a `Result`, consuming the response.
    pub fn into_result(self) -> Result<Vec<u8>, ExtensionError> {
        match self {
            Self::Ok(payload) => Ok(payload),
            Self::Err(error) => Err(error),
        }
    }
}

impl From<Result<Vec<u8>, ExtensionError>> for RuntimeResponse {
    fn from(result: Result<Vec<u8>, ExtensionError>) -> Self {
        match result {
            Ok(payload) => Self::Ok(payload),
            Err(error) => Self::Err(error),
        }
    }
}
