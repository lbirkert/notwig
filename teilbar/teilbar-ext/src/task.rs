//! Guest task storage and host call scheduling.
//!
//! The host owns the scheduler. A guest only stores its task futures and asks
//! the host to start or poll calls. A task returns `Pending` only after it has
//! enqueued exactly one host call.

use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::ffi::c_void;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, Weak};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

use crate::state::SharedState;

use serde::{Deserialize, Serialize};

use crate::extension::Extension;
use crate::extension_point::ExtensionPoint;
use crate::message::MessageBus;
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

/// One completed or in-flight extension call in a frame's call waterfall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionCallEntry {
    /// Stable id within the frame.
    pub id: u64,
    /// Parent call id, when this call was nested inside another call.
    pub parent: Option<u64>,
    /// Nesting depth; root calls are zero.
    pub depth: usize,
    /// Invoked method name.
    pub method: String,
    /// Target implementation id.
    pub target: String,
    /// Elapsed time. In-flight calls report their current elapsed time.
    pub duration_us: Option<u64>,
}

/// Shared, frame-scoped extension call trace.
///
/// Hosts attach one trace to their runtime call interface. Every extension
/// call made through a context's transport is recorded with its parent and
/// depth, which is enough to render a per-frame call waterfall.
#[derive(Debug, Clone, Default)]
pub struct ExtensionCallTrace {
    inner: Arc<Mutex<TraceInner>>,
}

#[derive(Debug, Default)]
struct TraceInner {
    next_id: u64,
    entries: Vec<TraceEntry>,
}

#[derive(Debug)]
struct TraceEntry {
    id: u64,
    parent: Option<u64>,
    depth: usize,
    method: String,
    target: String,
    started: Instant,
    duration: Option<Duration>,
}

type ActiveCall = (usize, u64);

thread_local! {
    static ACTIVE_CALLS: RefCell<Vec<ActiveCall>> = const { RefCell::new(Vec::new()) };
}

impl ExtensionCallTrace {
    /// Clears the previous frame and starts a new trace timeline.
    pub fn begin_frame(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.entries.clear();
            inner.next_id = 0;
        }
    }

    /// Returns a snapshot of all calls recorded since the last frame reset.
    #[must_use]
    pub fn entries(&self) -> Vec<ExtensionCallEntry> {
        let Ok(inner) = self.inner.lock() else {
            return Vec::new();
        };
        inner
            .entries
            .iter()
            .map(|entry| {
                let elapsed = entry.duration.unwrap_or_else(|| entry.started.elapsed());
                ExtensionCallEntry {
                    id: entry.id,
                    parent: entry.parent,
                    depth: entry.depth,
                    method: entry.method.clone(),
                    target: entry.target.clone(),
                    duration_us: Some(u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX)),
                }
            })
            .collect()
    }

    fn key(&self) -> usize {
        Arc::as_ptr(&self.inner) as usize
    }

    fn begin_call(&self, method: &str, target: &RemoteTarget) -> u64 {
        let key = self.key();
        let active_parent = ACTIVE_CALLS.with(|calls| {
            calls
                .borrow()
                .iter()
                .rev()
                .find(|(trace, _)| *trace == key)
                .map(|(_, id)| *id)
        });
        let mut inner = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (parent, depth) = active_parent
            .and_then(|id| {
                inner
                    .entries
                    .iter()
                    .find(|entry| entry.id == id)
                    .map(|entry| (id, entry.depth + 1))
            })
            .map_or((None, 0), |(id, depth)| (Some(id), depth));
        let id = inner.next_id;
        inner.next_id += 1;
        inner.entries.push(TraceEntry {
            id,
            parent,
            depth,
            method: method.to_owned(),
            target: target.implementation_id.clone(),
            started: Instant::now(),
            duration: None,
        });
        id
    }

    fn enter(&self, id: u64) {
        let key = self.key();
        ACTIVE_CALLS.with(|calls| calls.borrow_mut().push((key, id)));
    }

    fn exit(&self, id: u64) {
        let key = self.key();
        ACTIVE_CALLS.with(|calls| {
            let mut calls = calls.borrow_mut();
            if let Some(index) = calls
                .iter()
                .rposition(|(trace, call)| *trace == key && *call == id)
            {
                calls.remove(index);
            }
        });
    }

    fn finish(&self, id: u64) {
        if let Ok(mut inner) = self.inner.lock()
            && let Some(entry) = inner.entries.iter_mut().find(|entry| entry.id == id)
            && entry.duration.is_none()
        {
            entry.duration = Some(entry.started.elapsed());
        }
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

/// Runtime platform on which the host is executing.
///
/// This is the host OS, not the extension target. A WASM extension loaded on
/// macOS therefore sees [`ExtensionPlatform::MacOs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExtensionPlatform {
    /// macOS.
    MacOs,
    /// Windows.
    Windows,
    /// Linux.
    Linux,
    /// Browser / WebAssembly host.
    Web,
}

impl ExtensionPlatform {
    /// Returns the platform for the current build, or [`Self::Web`] on
    /// WebAssembly.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Web
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }

    /// Returns `true` when the host runs on macOS.
    #[must_use]
    pub const fn is_macos(self) -> bool {
        matches!(self, Self::MacOs)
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

    /// Returns the platform on which the host is executing.
    fn platform(&self) -> ExtensionPlatform {
        ExtensionPlatform::current()
    }

    /// Returns the shared call trace, when the host records one.
    fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        None
    }

    /// Returns the runtime message bus used by cache invalidation.
    fn messages(&self) -> Option<Arc<MessageBus>> {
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
    trace: Option<Arc<ExtensionCallTrace>>,
    messages: Arc<MessageBus>,
}

impl LocalRuntimeCalls {
    /// Creates local calls that expose `state` to extensions.
    #[must_use]
    pub fn with_state(state: SharedState) -> Self {
        Self {
            state,
            trace: Some(Arc::new(ExtensionCallTrace::default())),
            messages: Arc::new(MessageBus::default()),
        }
    }

    /// Attaches an existing call trace.
    #[must_use]
    pub fn with_trace(mut self, trace: Arc<ExtensionCallTrace>) -> Self {
        self.trace = Some(trace);
        self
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

    fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        self.trace.clone()
    }

    fn messages(&self) -> Option<Arc<MessageBus>> {
        Some(Arc::clone(&self.messages))
    }
}

/// Per-task handle exposed to async extension implementations.
#[derive(Clone)]
pub struct ExtensionContext {
    task_id: u64,
    calls: Arc<dyn RuntimeCalls>,
    local: Option<Weak<Extension>>,
    generation: u64,
    platform: ExtensionPlatform,
    trace: Option<Arc<ExtensionCallTrace>>,
    pub(crate) cache_store: Option<Arc<crate::cache::ExtensionCache>>,
    pub(crate) cache_scope: String,
    pub(crate) messages: Option<Arc<MessageBus>>,
}

impl ExtensionContext {
    /// Creates a task context for one host call chain.
    #[must_use]
    pub fn new(task_id: u64, calls: Arc<dyn RuntimeCalls>, generation: u64) -> Self {
        let platform = calls.platform();
        let trace = calls.call_trace();
        let messages = calls.messages();
        Self {
            task_id,
            calls,
            local: None,
            generation,
            platform,
            trace,
            cache_store: None,
            cache_scope: String::new(),
            messages,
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
        let platform = calls.platform();
        let trace = calls.call_trace();
        let messages = calls.messages();
        Self {
            task_id,
            calls,
            local: Some(local),
            generation,
            platform,
            trace,
            cache_store: None,
            cache_scope: String::new(),
            messages,
        }
    }

    pub(crate) fn with_cache(
        mut self,
        store: Arc<crate::cache::ExtensionCache>,
        scope: String,
    ) -> Self {
        self.cache_store = Some(store);
        self.cache_scope = scope;
        self
    }

    /// Returns the host task id for this call chain.
    #[must_use]
    pub const fn task_id(&self) -> u64 {
        self.task_id
    }

    /// Returns the host platform on which this extension is executing.
    #[must_use]
    pub const fn platform(&self) -> ExtensionPlatform {
        self.platform
    }

    /// Returns the shared per-frame call trace, when the host records one.
    #[must_use]
    pub fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        self.trace.clone()
    }

    /// Resolves the single active implementation selected by `point` or key.
    #[must_use]
    pub fn extension<P: ExtensionPoint>(&self, point: P) -> P::Handle {
        let transport = self.transport();
        let target = transport
            .targets(&point.target_id(), P::HASH, P::ABI_VERSION)
            .ok()
            .and_then(|mut targets| targets.drain(..).next())
            .unwrap_or_else(|| RemoteTarget::new(point.target_id(), self.generation));
        let _ = point;
        P::create_handle(transport, target)
    }

    /// Resolves every implementation of a key family, ordered by key hash.
    pub fn extensions<K: ExtensionPoint>(&self) -> Result<Vec<K::Handle>, ExtensionError> {
        let Some(all_target_id) = K::all_target_id() else {
            return Err(ExtensionError::new(format!(
                "{} is not an extension key",
                K::id()
            )));
        };
        let transport = self.transport();
        let targets = transport.targets(&all_target_id, K::HASH, K::ABI_VERSION)?;
        Ok(targets
            .into_iter()
            .map(|target| K::create_handle(transport.clone(), target))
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
        let transport: SharedRpcTransport = if let Some(local) = &self.local {
            Arc::new(crate::extension::LocalTransport::new(
                local.clone(),
                Arc::clone(&self.calls),
                self.task_id,
                self.generation,
            ))
        } else {
            runtime_transport(Arc::clone(&self.calls), self.task_id)
        };
        if let Some(trace) = &self.trace {
            Arc::new(TracedTransport {
                inner: transport,
                trace: Arc::clone(trace),
            })
        } else {
            transport
        }
    }
}

pub(crate) fn runtime_transport(calls: Arc<dyn RuntimeCalls>, task_id: u64) -> SharedRpcTransport {
    Arc::new(HostCallTransport { calls, task_id })
}

struct TracedTransport {
    inner: SharedRpcTransport,
    trace: Arc<ExtensionCallTrace>,
}

impl RpcTransport for TracedTransport {
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        let id = self.trace.begin_call(method, target);
        self.trace.enter(id);
        let result = self
            .inner
            .invoke(target, trait_hash, abi_version, method, payload);
        self.trace.exit(id);
        self.trace.finish(id);
        result
    }

    fn invoke_task(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Task<Result<Vec<u8>, ExtensionError>> {
        let id = self.trace.begin_call(method, target);
        Task::new(TracedFuture {
            inner: self
                .inner
                .invoke_task(target, trait_hash, abi_version, method, payload),
            trace: Arc::clone(&self.trace),
            id,
            finished: false,
        })
    }

    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        self.inner.targets(point_id, trait_hash, abi_version)
    }
}

struct TracedFuture<T> {
    inner: Task<T>,
    trace: Arc<ExtensionCallTrace>,
    id: u64,
    finished: bool,
}

impl<T> Future for TracedFuture<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let this = self.get_mut();
        this.trace.enter(this.id);
        let poll = Pin::new(&mut this.inner).poll(cx);
        this.trace.exit(this.id);
        if let Poll::Ready(_) = &poll
            && !this.finished
        {
            this.trace.finish(this.id);
            this.finished = true;
        }
        poll
    }
}

impl<T> Drop for TracedFuture<T> {
    fn drop(&mut self) {
        if !self.finished {
            self.trace.finish(self.id);
        }
    }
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
