//! Guest task storage and host call scheduling.
//!
//! The host owns the scheduler. A guest only stores its task futures and asks
//! the host to start or poll calls. A task returns `Pending` only after it has
//! enqueued exactly one host call.

use std::any::{Any, TypeId};
use std::ffi::c_void;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Weak};
use std::task::{Context, Poll, Waker};

use crate::state::SharedState;

use serde::{Deserialize, Serialize};

use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;
use crate::rpc::{ExtensionError, RemoteTarget, RpcTransport, SharedRpcTransport};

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
pub struct RuntimeCallRequest {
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
pub trait RuntimeCalls: Send + Sync {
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

    /// Returns one host-published value by type, when available.
    fn state(&self, _type_id: TypeId) -> Option<Arc<dyn Any + Send + Sync>> {
        None
    }
}

/// Host calls for a purely in-process runtime.
///
/// Local targets are resolved by [`ExtensionContext`] and dispatched directly. Any call that
/// reaches the host fallback is reported as an error.
#[derive(Debug, Clone, Default)]
pub struct LocalRuntimeCalls {
    state: SharedState,
}

impl LocalRuntimeCalls {
    /// Creates local calls that expose `state` to extensions.
    #[must_use]
    pub fn with_state(state: SharedState) -> Self {
        Self { state }
    }

    /// Returns the shared state table.
    #[must_use]
    pub fn state(&self) -> &SharedState {
        &self.state
    }
}

impl RuntimeCalls for LocalRuntimeCalls {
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

    fn state(&self, type_id: TypeId) -> Option<Arc<dyn Any + Send + Sync>> {
        self.state.get_erased(type_id)
    }
}

/// Per-task handle exposed to async extension implementations.
#[derive(Clone)]
pub struct ExtensionContext {
    task_id: u64,
    calls: Arc<dyn RuntimeCalls>,
    local: Option<Weak<Extension>>,
    generation: u64,
}

impl ExtensionContext {
    /// Creates a task context for one host call chain.
    #[must_use]
    pub fn new(task_id: u64, calls: Arc<dyn RuntimeCalls>, generation: u64) -> Self {
        Self {
            task_id,
            calls,
            local: None,
            generation,
        }
    }

    /// Creates a task context with a local runtime fast path.
    #[must_use]
    pub fn with_local(
        task_id: u64,
        calls: Arc<dyn RuntimeCalls>,
        local: Weak<Extension>,
        generation: u64,
    ) -> Self {
        Self {
            task_id,
            calls,
            local: Some(local),
            generation,
        }
    }

    /// Returns the host task id for this call chain.
    #[must_use]
    pub const fn task_id(&self) -> u64 {
        self.task_id
    }

    /// Resolves the single active implementation of a typed point.
    #[must_use]
    pub fn extension<P: ExtensionPoint>(&self, point: P) -> P::Handle {
        let transport = self.transport();
        let target = transport
            .targets(&P::id(), P::HASH, P::ABI_VERSION)
            .ok()
            .and_then(|mut targets| targets.drain(..).next())
            .unwrap_or_else(|| RemoteTarget::new(P::id(), self.generation));
        let _ = point;
        P::create_handle(transport, target)
    }

    /// Resolves every active implementation of a typed point.
    pub fn extensions<P: ExtensionPoint>(
        &self,
        point: P,
    ) -> Result<Vec<P::Handle>, ExtensionError> {
        let transport = self.transport();
        let targets = transport.targets(&P::id(), P::HASH, P::ABI_VERSION)?;
        let _ = point;
        Ok(targets
            .into_iter()
            .map(|target| P::create_handle(transport.clone(), target))
            .collect())
    }

    /// Reads host-published state of type `T`.
    ///
    /// Hosts publish values on the runtime before building extension contexts.
    /// Extensions can consume snapshots, services, or frame-scoped handles this
    /// way without adding them to the ABI payload.
    #[must_use]
    pub fn state<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let value = self.calls.state(TypeId::of::<T>())?;
        value.downcast::<T>().ok()
    }

    pub(crate) fn transport(&self) -> SharedRpcTransport {
        if let Some(local) = &self.local {
            Arc::new(crate::extension::LocalTransport::new(
                local.clone(),
                Arc::clone(&self.calls),
                self.task_id,
                self.generation,
            ))
        } else {
            runtime_transport(Arc::clone(&self.calls), self.task_id)
        }
    }
}

pub(crate) fn runtime_transport(calls: Arc<dyn RuntimeCalls>, task_id: u64) -> SharedRpcTransport {
    Arc::new(HostCallTransport { calls, task_id })
}

struct HostCallTransport {
    calls: Arc<dyn RuntimeCalls>,
    task_id: u64,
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
            task_id: self.task_id,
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
    calls: Arc<dyn RuntimeCalls>,
    task_id: u64,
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
            this.task_id,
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
pub struct RuntimeApi {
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
