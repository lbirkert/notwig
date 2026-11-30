//! Cooperative task runtime for suspendable extension calls.
//!
//! A [`Task`] never crosses an ABI. It lives in the runtime that created it and
//! is driven by [`TaskRuntime::run`]. Nested calls start a child task at the
//! front of the ready queue; completing the child resumes the parent, so calls
//! are depth-first without growing the native stack.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::task::{Context, Poll, Wake, Waker};

use crate::extension_point::ExtensionPoint;
use crate::rpc::{ExtensionError, ExtensionTrait, RemoteTarget, RpcTransport, SharedRpcTransport};
use crate::runtime::RuntimeRequest;

thread_local! {
    static CURRENT: RefCell<Option<TaskContext>> = const { RefCell::new(None) };
}

/// Stable task identifier within one runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u64);

impl TaskId {
    /// Returns the numeric id.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Encoded result produced by a task.
pub type TaskReply = Result<Vec<u8>, ExtensionError>;

type BoxedTask = Pin<Box<dyn Future<Output = TaskReply> + Send + 'static>>;

/// Boxed, single-allocation future returned by an async extension method.
///
/// The future is `Send` so a runtime can be shared across a host thread;
/// runtimes still poll one task at a time.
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

/// Outcome of one bounded runtime step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    /// No task was ready.
    Idle,
    /// The poll budget was exhausted while work remained.
    BudgetExhausted,
}

/// State of one task as observed by a host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    /// The task has not completed.
    Pending,
    /// A reply is available through [`TaskRuntime::take_reply`].
    Ready,
    /// The task was cancelled or dropped.
    Cancelled,
}

/// Processes one request into a task.
pub trait TaskDispatch: Send + Sync {
    /// Builds the task for `request`. The runtime assigns `task` before calling
    /// this so nested calls can reference their own task id.
    fn dispatch_task(
        &self,
        runtime: &TaskRuntime,
        task: TaskId,
        request: &RuntimeRequest,
    ) -> Option<Task<TaskReply>>;
}

struct TaskSlot {
    future: Option<BoxedTask>,
    parent: Option<TaskId>,
    scheduled: bool,
    running: bool,
    woken: bool,
    reply: Option<TaskReply>,
}

#[derive(Default)]
struct RuntimeState {
    slots: BTreeMap<TaskId, TaskSlot>,
    ready: VecDeque<TaskId>,
}

struct TaskRuntimeInner {
    state: Mutex<RuntimeState>,
    dispatch: Option<Arc<dyn TaskDispatch>>,
    next: AtomicU64,
}

/// Shared task runtime handle.
#[derive(Clone)]
pub struct TaskRuntime {
    inner: Arc<TaskRuntimeInner>,
}

/// Current task while a task is being polled on this thread.
#[derive(Clone)]
pub struct TaskContext {
    runtime: TaskRuntime,
    task: TaskId,
}

impl TaskContext {
    /// Returns the running task id.
    #[must_use]
    pub const fn task(&self) -> TaskId {
        self.task
    }

    /// Returns the owning runtime.
    #[must_use]
    pub fn runtime(&self) -> &TaskRuntime {
        &self.runtime
    }
}

impl TaskRuntime {
    /// Creates a runtime without a dispatcher.
    #[must_use]
    pub fn new() -> Self {
        Self::from_dispatch(None)
    }

    /// Creates a runtime with a request dispatcher.
    #[must_use]
    pub fn with_dispatch(dispatch: Arc<dyn TaskDispatch>) -> Self {
        Self::from_dispatch(Some(dispatch))
    }

    fn from_dispatch(dispatch: Option<Arc<dyn TaskDispatch>>) -> Self {
        Self {
            inner: Arc::new(TaskRuntimeInner {
                state: Mutex::new(RuntimeState::default()),
                dispatch,
                next: AtomicU64::new(0),
            }),
        }
    }

    /// Returns the context of the task currently being polled on this thread.
    #[must_use]
    pub fn current() -> Option<TaskContext> {
        CURRENT.with(|slot| slot.borrow().clone())
    }

    /// Returns a transport that turns interface calls into child tasks.
    #[must_use]
    pub fn transport(&self) -> SharedRpcTransport {
        Arc::new(TaskTransport {
            runtime: self.clone(),
        })
    }

    fn lock(&self) -> MutexGuard<'_, RuntimeState> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn next_id(&self) -> TaskId {
        TaskId(self.inner.next.fetch_add(1, Ordering::Relaxed) + 1)
    }

    /// Starts a future as a task.
    pub fn start(
        &self,
        future: impl Future<Output = TaskReply> + Send + 'static,
        parent: Option<TaskId>,
        front: bool,
    ) -> TaskId {
        let id = self.next_id();
        let mut state = self.lock();
        state.slots.insert(
            id,
            TaskSlot {
                future: Some(Box::pin(future)),
                parent,
                scheduled: false,
                running: false,
                woken: false,
                reply: None,
            },
        );
        schedule_locked(&mut state, id, front);
        id
    }

    /// Starts a request as a task through the runtime dispatcher.
    pub fn start_request(
        &self,
        request: RuntimeRequest,
        parent: Option<TaskId>,
        front: bool,
    ) -> Option<TaskId> {
        let dispatch = Arc::clone(self.inner.dispatch.as_ref()?);
        let id = self.next_id();
        {
            let mut state = self.lock();
            state.slots.insert(
                id,
                TaskSlot {
                    future: None,
                    parent,
                    scheduled: false,
                    running: false,
                    woken: false,
                    reply: None,
                },
            );
        }
        let Some(task) = dispatch.dispatch_task(self, id, &request) else {
            let _ = self.lock().slots.remove(&id);
            return None;
        };
        let mut state = self.lock();
        let slot = state.slots.get_mut(&id)?;
        slot.future = Some(task.0);
        schedule_locked(&mut state, id, front);
        Some(id)
    }

    /// Polls up to `budget` ready tasks.
    pub fn run(&self, budget: usize) -> RunOutcome {
        let mut polled = 0;
        while polled < budget {
            let Some(id) = self.pop_ready() else {
                return RunOutcome::Idle;
            };
            let _ = self.poll_task(id);
            polled += 1;
        }
        RunOutcome::BudgetExhausted
    }

    /// Polls one task if it is ready.
    pub fn poll_one(&self, id: TaskId) -> TaskStatus {
        let state = self.lock();
        let Some(slot) = state.slots.get(&id) else {
            return TaskStatus::Cancelled;
        };
        if slot.reply.is_some() {
            return TaskStatus::Ready;
        }
        if slot.future.is_none() || slot.running {
            return TaskStatus::Pending;
        }
        drop(state);
        let _ = self.poll_task(id);
        let state = self.lock();
        match state.slots.get(&id) {
            None => TaskStatus::Cancelled,
            Some(slot) if slot.reply.is_some() => TaskStatus::Ready,
            Some(_) => TaskStatus::Pending,
        }
    }

    /// Marks a task ready to be polled.
    pub fn wake(&self, id: TaskId) {
        let mut state = self.lock();
        let Some(slot) = state.slots.get_mut(&id) else {
            return;
        };
        if slot.running {
            slot.woken = true;
            return;
        }
        if slot.future.is_none() {
            return;
        }
        schedule_locked(&mut state, id, false);
    }

    /// Cancels a task and drops its future.
    pub fn cancel(&self, id: TaskId) {
        let (slot, parent) = {
            let mut state = self.lock();
            let Some(slot) = state.slots.remove(&id) else {
                return;
            };
            let parent = slot.parent;
            (slot, parent)
        };
        // Dropping the future may drop nested calls, which re-enter `cancel`.
        // Never hold the state lock across that drop.
        drop(slot);
        if let Some(parent) = parent {
            let mut state = self.lock();
            schedule_locked(&mut state, parent, true);
        }
    }

    /// Returns whether the task still exists.
    #[must_use]
    pub fn contains(&self, id: TaskId) -> bool {
        self.lock().slots.contains_key(&id)
    }

    /// Returns the number of live tasks.
    #[must_use]
    pub fn active_tasks(&self) -> usize {
        self.lock().slots.len()
    }

    /// Removes and returns a completed reply.
    pub fn take_reply(&self, id: TaskId) -> Option<TaskReply> {
        let mut state = self.lock();
        let slot = state.slots.get(&id)?;
        slot.reply.as_ref()?;
        state.slots.remove(&id).and_then(|slot| slot.reply)
    }

    fn pop_ready(&self) -> Option<TaskId> {
        let mut state = self.lock();
        let id = state.ready.pop_front()?;
        if let Some(slot) = state.slots.get_mut(&id) {
            slot.scheduled = false;
        }
        Some(id)
    }

    fn poll_task(&self, id: TaskId) -> bool {
        let (mut future, waker) = {
            let mut state = self.lock();
            let Some(slot) = state.slots.get_mut(&id) else {
                return true;
            };
            let Some(future) = slot.future.take() else {
                return true;
            };
            slot.running = true;
            let waker = Waker::from(Arc::new(TaskWaker {
                inner: Arc::downgrade(&self.inner),
                id,
            }));
            (future, waker)
        };
        CURRENT.with(|slot| {
            *slot.borrow_mut() = Some(TaskContext {
                runtime: self.clone(),
                task: id,
            });
        });
        let mut cx = Context::from_waker(&waker);
        let poll = future.as_mut().poll(&mut cx);
        CURRENT.with(|slot| {
            *slot.borrow_mut() = None;
        });
        let mut state = self.lock();
        let Some(slot) = state.slots.get_mut(&id) else {
            return true;
        };
        slot.running = false;
        match poll {
            Poll::Ready(reply) => {
                slot.future = None;
                slot.reply = Some(reply);
                slot.woken = false;
                let parent = slot.parent;
                drop(state);
                if let Some(parent) = parent {
                    let mut state = self.lock();
                    schedule_locked(&mut state, parent, true);
                }
                true
            }
            Poll::Pending => {
                slot.future = Some(future);
                if slot.woken {
                    slot.woken = false;
                    drop(state);
                    let mut state = self.lock();
                    schedule_locked(&mut state, id, false);
                }
                false
            }
        }
    }
}

impl Default for TaskRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for TaskRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TaskRuntime").finish_non_exhaustive()
    }
}

fn schedule_locked(state: &mut RuntimeState, id: TaskId, front: bool) {
    let ready = state
        .slots
        .get(&id)
        .is_some_and(|slot| slot.future.is_some() && !slot.scheduled && !slot.running);
    if !ready {
        return;
    }
    if let Some(slot) = state.slots.get_mut(&id) {
        slot.scheduled = true;
    }
    if front {
        state.ready.push_front(id);
    } else {
        state.ready.push_back(id);
    }
}

/// Drives a future to completion on the current thread.
///
/// This is the compatibility bridge for synchronous host call sites. It can
/// drive futures that complete without an external wakeup; futures that yield to
/// a task runtime or await real I/O need `TaskRuntime` polling instead.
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

struct TaskWaker {
    inner: Weak<TaskRuntimeInner>,
    id: TaskId,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Some(inner) = self.inner.upgrade() {
            TaskRuntime { inner }.wake(self.id);
        }
    }
}

/// Per-task handle for spawning, yielding, and cancelling work.
#[derive(Clone)]
pub struct Cx {
    runtime: TaskRuntime,
    task: TaskId,
    transport: Option<SharedRpcTransport>,
    generation: u64,
}

impl Cx {
    pub(crate) fn new(
        runtime: TaskRuntime,
        task: TaskId,
        transport: Option<SharedRpcTransport>,
        generation: u64,
    ) -> Self {
        Self {
            runtime,
            task,
            transport,
            generation,
        }
    }

    /// Returns the running task id.
    #[must_use]
    pub const fn task(&self) -> TaskId {
        self.task
    }

    /// Returns the owning runtime.
    #[must_use]
    pub fn runtime(&self) -> &TaskRuntime {
        &self.runtime
    }

    fn transport(&self) -> SharedRpcTransport {
        self.transport
            .clone()
            .unwrap_or_else(|| self.runtime.transport())
    }

    /// Resolves the single active implementation of a typed point.
    #[must_use]
    pub fn get_extension<T: ExtensionTrait + ?Sized>(&self, point: ExtensionPoint<T>) -> T::Handle {
        T::create_handle(
            self.transport(),
            RemoteTarget::new(point.id(), self.generation),
        )
    }

    /// Resolves every active implementation of a typed point.
    pub fn get_extensions<T: ExtensionTrait + ?Sized>(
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

    /// Spawns a detached task and returns a task that completes with it.
    #[must_use]
    pub fn spawn<F>(&self, future: F) -> Task<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let child = self.runtime.start(
            async move {
                future.await;
                Ok(Vec::new())
            },
            Some(self.task),
            false,
        );
        let runtime = self.runtime.clone();
        Task::new(async move {
            loop {
                if runtime.take_reply(child).is_some() {
                    return;
                }
                if !runtime.contains(child) {
                    return;
                }
                std::future::poll_fn(|_| Poll::<()>::Pending).await;
            }
        })
    }

    /// Yields once so other ready tasks run first.
    #[must_use]
    pub fn yield_now(&self) -> Task<()> {
        Task::new(YieldNow {
            runtime: self.runtime.clone(),
            task: self.task,
            yielded: false,
        })
    }

    /// Cancels a task in this runtime.
    pub fn cancel(&self, task: TaskId) {
        self.runtime.cancel(task);
    }
}

struct YieldNow {
    runtime: TaskRuntime,
    task: TaskId,
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        self.runtime.wake(self.task);
        Poll::Pending
    }
}

struct Call {
    runtime: TaskRuntime,
    child: TaskId,
}

impl Future for Call {
    type Output = TaskReply;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<TaskReply> {
        if let Some(reply) = self.runtime.take_reply(self.child) {
            return Poll::Ready(reply);
        }
        if !self.runtime.contains(self.child) {
            return Poll::Ready(Err(ExtensionError::new("task call was cancelled")));
        }
        Poll::Pending
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        if self.runtime.contains(self.child) {
            self.runtime.cancel(self.child);
        }
    }
}

struct TaskTransport {
    runtime: TaskRuntime,
}

impl RpcTransport for TaskTransport {
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        if TaskRuntime::current().is_some() {
            return Err(ExtensionError::new(
                "synchronous call attempted inside a task",
            ));
        }
        let request = RuntimeRequest {
            target: target.clone(),
            trait_hash,
            abi_version,
            method: method.to_owned(),
            payload: payload.to_vec(),
        };
        let id = self
            .runtime
            .start_request(request, None, false)
            .ok_or_else(|| ExtensionError::new("task runtime has no dispatcher"))?;
        loop {
            let _ = self.runtime.run(1024);
            if let Some(reply) = self.runtime.take_reply(id) {
                return reply;
            }
            if !self.runtime.contains(id) {
                return Err(ExtensionError::new("task was cancelled"));
            }
        }
    }

    fn invoke_task(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Task<Result<Vec<u8>, ExtensionError>> {
        let Some(current) = TaskRuntime::current() else {
            return Task::ready(self.invoke(target, trait_hash, abi_version, method, payload));
        };
        let request = RuntimeRequest {
            target: target.clone(),
            trait_hash,
            abi_version,
            method: method.to_owned(),
            payload: payload.to_vec(),
        };
        let Some(child) = current
            .runtime
            .start_request(request, Some(current.task), true)
        else {
            return Task::ready(Err(ExtensionError::new("task runtime has no dispatcher")));
        };
        let runtime = current.runtime.clone();
        Task::new(Call { runtime, child })
    }
}
