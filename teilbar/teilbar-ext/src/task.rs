//! Guest task storage and host call scheduling.
//!
//! The host owns the scheduler. A guest only stores its task futures and asks
//! the host to start or poll calls. A task returns `Pending` only after it has
//! enqueued exactly one host call.

use std::ffi::c_void;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Weak};
use std::task::{Context, Poll, Waker};

use serde::{Deserialize, Serialize};

use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;
use crate::rpc::{ExtensionError, ExtensionTrait, RemoteTarget, RpcTransport, SharedRpcTransport};

/// Boxed, single-allocation future returned by an async extension method.
pub struct Task<T>(Pin<Box<dyn Future<Output = T> + Send + 'static>>);

impl<T> Task<T> {
    /// Wraps a future.
    #[must_use]
    pub fn new(future: impl Future<Output = T> + Send + 'static) -> Self {
        Self(Box::pin(future))
    }

    /// Returns an already-completed task.
    #[must_use]
    pub fn ready(value: T) -> Self
    where
        T: Send + 'static,
    {
        Self::new(std::future::ready(value))
    }

    /// Maps the output of this task.
    #[must_use]
    pub fn map<U>(self, f: impl FnOnce(T) -> U + Send + 'static) -> Task<U>
    where
        T: 'static,
        U: Send + 'static,
    {
        Task::new(async move { f(self.await) })
    }
}

impl<T> Future for Task<T> {
    type Output = T;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        self.0.as_mut().poll(cx)
    }
}

impl<T> std::fmt::Debug for Task<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Task").finish_non_exhaustive()
    }
}

/// One host call request sent from a guest task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostCallRequest {
    /// Target implementation.
    pub target: RemoteTarget,
    /// Structural interface hash.
    pub trait_hash: u64,
    /// Caller ABI version.
    pub abi_version: u32,
    /// Method id.
    pub method: String,
    /// Bitcode-encoded request payload.
    pub payload: Vec<u8>,
}

/// Result of polling a guest task or a host call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskPoll {
    /// The operation is still suspended.
    Pending,
    /// The operation completed with an encoded reply.
    Ready(Vec<u8>),
    /// The operation failed.
    Error(ExtensionError),
}

impl From<Result<Vec<u8>, ExtensionError>> for TaskPoll {
    fn from(result: Result<Vec<u8>, ExtensionError>) -> Self {
        match result {
            Ok(bytes) => Self::Ready(bytes),
            Err(error) => Self::Error(error),
        }
    }
}

/// Host-side call interface used by the guest.
pub trait HostCalls: Send + Sync {
    /// Enqueues one call for `caller` and returns its host call id.
    fn call_start(
        &self,
        caller: u64,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<u64, ExtensionError>;

    /// Polls one host call.
    fn call_poll(&self, call: u64) -> TaskPoll;

    /// Resolves the active targets of a typed point.
    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError>;
}

/// Host calls for a purely in-process runtime.
///
/// Local targets are resolved by [`Cx`] and dispatched directly. Any call that
/// reaches the host fallback is reported as an error.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalHostCalls;

impl HostCalls for LocalHostCalls {
    fn call_start(
        &self,
        _caller: u64,
        _target: &RemoteTarget,
        _trait_hash: u64,
        _abi_version: u32,
        _method: &'static str,
        _payload: &[u8],
    ) -> Result<u64, ExtensionError> {
        Err(ExtensionError::new(
            "no host extension runtime is attached to this in-process context",
        ))
    }

    fn call_poll(&self, _call: u64) -> TaskPoll {
        TaskPoll::Error(ExtensionError::new(
            "no host extension runtime is attached to this in-process context",
        ))
    }

    fn targets(
        &self,
        _point_id: &str,
        _trait_hash: u64,
        _abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        Ok(Vec::new())
    }
}

/// Per-task handle exposed to async extension implementations.
#[derive(Clone)]
pub struct Cx {
    host_task: u64,
    calls: Arc<dyn HostCalls>,
    local: Option<Weak<Extension>>,
    generation: u64,
}

impl Cx {
    /// Creates a task context for one host call chain.
    #[must_use]
    pub fn new(host_task: u64, calls: Arc<dyn HostCalls>, generation: u64) -> Self {
        Self {
            host_task,
            calls,
            local: None,
            generation,
        }
    }

    /// Creates a task context with a local runtime fast path.
    #[must_use]
    pub fn with_local(
        host_task: u64,
        calls: Arc<dyn HostCalls>,
        local: Weak<Extension>,
        generation: u64,
    ) -> Self {
        Self {
            host_task,
            calls,
            local: Some(local),
            generation,
        }
    }

    /// Returns the host task id for this call chain.
    #[must_use]
    pub const fn host_task(&self) -> u64 {
        self.host_task
    }

    /// Resolves the single active implementation of a typed point.
    #[must_use]
    pub fn extension<T: ExtensionTrait + ?Sized>(&self, point: ExtensionPoint<T>) -> T::Handle {
        let transport = self.transport();
        let target = transport
            .targets(point.id(), T::HASH, T::ABI_VERSION)
            .ok()
            .and_then(|mut targets| targets.drain(..).next())
            .unwrap_or_else(|| RemoteTarget::new(point.id(), self.generation));
        T::create_handle(transport, target)
    }

    /// Resolves every active implementation of a typed point.
    pub fn extensions<T: ExtensionTrait + ?Sized>(
        &self,
        point: ExtensionPoint<T>,
    ) -> Result<Vec<T::Handle>, ExtensionError> {
        let transport = self.transport();
        let targets = transport.targets(point.id(), T::HASH, T::ABI_VERSION)?;
        Ok(targets
            .into_iter()
            .map(|target| T::create_handle(transport.clone(), target))
            .collect())
    }

    pub(crate) fn transport(&self) -> SharedRpcTransport {
        if let Some(local) = &self.local {
            Arc::new(crate::extension::LocalTransport::new(
                local.clone(),
                Arc::clone(&self.calls),
                self.host_task,
                self.generation,
            ))
        } else {
            host_transport(Arc::clone(&self.calls), self.host_task)
        }
    }
}

pub(crate) fn host_transport(calls: Arc<dyn HostCalls>, host_task: u64) -> SharedRpcTransport {
    Arc::new(HostCallTransport { calls, host_task })
}

struct HostCallTransport {
    calls: Arc<dyn HostCalls>,
    host_task: u64,
}

impl RpcTransport for HostCallTransport {
    fn invoke(
        &self,
        _target: &RemoteTarget,
        _trait_hash: u64,
        _abi_version: u32,
        _method: &'static str,
        _payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        Err(ExtensionError::new(
            "synchronous calls are not supported on the host call transport",
        ))
    }

    fn invoke_task(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Task<Result<Vec<u8>, ExtensionError>> {
        Task::new(CallFuture {
            calls: Arc::clone(&self.calls),
            host_task: self.host_task,
            target: target.clone(),
            trait_hash,
            abi_version,
            method,
            payload: payload.to_vec(),
            call: None,
        })
    }

    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        self.calls.targets(point_id, trait_hash, abi_version)
    }
}

struct CallFuture {
    calls: Arc<dyn HostCalls>,
    host_task: u64,
    target: RemoteTarget,
    trait_hash: u64,
    abi_version: u32,
    method: &'static str,
    payload: Vec<u8>,
    call: Option<u64>,
}

impl Future for CallFuture {
    type Output = Result<Vec<u8>, ExtensionError>;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Some(call) = this.call {
            return match this.calls.call_poll(call) {
                TaskPoll::Pending => Poll::Pending,
                TaskPoll::Ready(bytes) => Poll::Ready(Ok(bytes)),
                TaskPoll::Error(error) => Poll::Ready(Err(error)),
            };
        }
        match this.calls.call_start(
            this.host_task,
            &this.target,
            this.trait_hash,
            this.abi_version,
            this.method,
            &this.payload,
        ) {
            Ok(call) => {
                this.call = Some(call);
                Poll::Pending
            }
            Err(error) => Poll::Ready(Err(error)),
        }
    }
}

/// Function table installed into a native extension library.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostApi {
    /// Host call state pointer.
    pub context: *const c_void,
    /// Queues one call and returns its id.
    pub call_start: unsafe extern "C" fn(*const c_void, u64, *const u8, usize) -> u64,
    /// Polls one call and writes serialized `TaskPoll` bytes.
    pub call_poll: unsafe extern "C" fn(*const c_void, u64, *mut u8, usize) -> i32,
    /// Resolves point targets and writes serialized `Vec<RemoteTarget>` bytes.
    pub targets:
        unsafe extern "C" fn(*const c_void, *const u8, usize, u64, u32, *mut u8, usize) -> i32,
}

/// Drives a future to completion on the current thread.
///
/// This is a temporary compatibility bridge for synchronous host call sites.
/// The task ABI replaces it; new author code must not use it.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}
