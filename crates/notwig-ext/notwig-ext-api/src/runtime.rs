//! Wire types for calls queued on an extension runtime.
//!
//! A runtime owns its instances on a dedicated thread. Callers never touch an
//! instance directly; generated handles enqueue a [`RuntimeRequest`] and wait
//! for one [`RuntimeResponse`]. The runtime processes its own queue while it
//! waits for an outbound call to finish, so self-calls and call cycles resolve
//! without deadlocking.

use serde::{Deserialize, Serialize};

use crate::rpc::{ExtensionError, RemoteTarget};

/// One queued call into an extension runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeRequest {
    /// Implementation the call targets.
    pub target: RemoteTarget,
    /// Stable trait id, such as `com.notwig.api.panel@1`.
    pub trait_id: String,
    /// Stable method id.
    pub method: String,
    /// Bitcode-encoded request payload.
    pub payload: Vec<u8>,
}

impl Default for RuntimeRequest {
    fn default() -> Self {
        Self {
            target: RemoteTarget::new(String::new(), 0),
            trait_id: String::new(),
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
