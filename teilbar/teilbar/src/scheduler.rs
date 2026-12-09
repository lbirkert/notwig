#![allow(dead_code)]
//! Host-global sequential scheduler for extension method calls.
//!
//! The scheduler owns one execution stack shared by all extensions. A task is a
//! guest method invocation; a call is a request from a task to another
//! extension. Calls are strictly sequential: a task returns [`TaskPoll::Pending`]
//! only after enqueuing exactly one call.

use std::collections::BTreeMap;

use teilbar_ext::{ExtensionError, RemoteTarget, RuntimeRequest};

/// Stable host task identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExtensionKey(u64);

impl ExtensionKey {
    /// Creates an id from its numeric value.
    pub const fn from_raw(id: u64) -> Self {
        Self(id)
    }
    pub const fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u64);

impl TaskId {
    /// Returns the numeric id.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Creates an id from its numeric value.
    pub const fn from_raw(id: u64) -> Self {
        Self(id)
    }
}

/// Stable call identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(u64);

impl CallId {
    /// Returns the numeric id.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Creates an id from its numeric value.
    pub const fn from_raw(id: u64) -> Self {
        Self(id)
    }
}

/// One frame on the execution stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// A suspended or running task.
    Task(TaskId),
    /// A call that has not started its callee yet.
    Call(CallId),
}

/// Result of polling one host task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskPoll {
    /// The task suspended after enqueuing exactly one call.
    Pending,
    /// The task completed with an encoded reply.
    Ready(Vec<u8>),
    /// The task failed.
    Error(ExtensionError),
}

/// Sink used by a guest task to enqueue calls and read replies during a poll.
pub trait CallSink {
    /// Enqueues a call and returns its id.
    fn enqueue(
        &mut self,
        caller: TaskId,
        extension: ExtensionKey,
        request: RuntimeRequest,
    ) -> CallId;

    /// Enqueues a call with a preassigned id.
    fn enqueue_at(
        &mut self,
        call: CallId,
        caller: TaskId,
        extension: ExtensionKey,
        request: RuntimeRequest,
    );

    /// Takes a completed call reply, if any.
    fn take_reply(&mut self, call: CallId) -> Option<Result<Vec<u8>, ExtensionError>>;
}

/// Host bridge for starting, polling, and releasing guest tasks.
pub trait RuntimeExtension {
    /// Starts a guest task for `request`.
    fn start_task(
        &mut self,
        extension: ExtensionKey,
        task_id: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError>;

    /// Polls one guest task. The task may enqueue at most one call.
    fn poll_task(
        &mut self,
        extension: ExtensionKey,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> TaskPoll;

    /// Releases a guest task after completion.
    fn release_task(&mut self, extension: ExtensionKey, guest_task: u64);

    /// Reports a completed call back to the host call table.
    fn call_completed(&mut self, _call: CallId, _reply: &Result<Vec<u8>, ExtensionError>) {}

    /// Resolves the active targets of a point.
    fn targets(
        &mut self,
        _point_id: &str,
        _trait_hash: u64,
        _abi_version: u32,
    ) -> Vec<RemoteTarget> {
        Vec::new()
    }
}

struct HostTask {
    extension: ExtensionKey,
    guest_task: u64,
    caller_call: Option<CallId>,
}

struct CallState {
    caller: TaskId,
    extension: ExtensionKey,
    request: RuntimeRequest,
    reply: Option<Result<Vec<u8>, ExtensionError>>,
}

struct Sink<'a> {
    calls: &'a mut BTreeMap<CallId, CallState>,
    stack: &'a mut Vec<Frame>,
    next_call: &'a mut u64,
    enqueued: usize,
}

impl CallSink for Sink<'_> {
    fn enqueue(
        &mut self,
        caller: TaskId,
        extension: ExtensionKey,
        request: RuntimeRequest,
    ) -> CallId {
        let id = CallId(*self.next_call);
        *self.next_call += 1;
        self.enqueue_at(id, caller, extension, request);
        id
    }

    fn enqueue_at(
        &mut self,
        call: CallId,
        caller: TaskId,
        extension: ExtensionKey,
        request: RuntimeRequest,
    ) {
        self.calls.insert(
            call,
            CallState {
                caller,
                extension,
                request,
                reply: None,
            },
        );
        self.stack.push(Frame::Call(call));
        self.enqueued += 1;
    }

    fn take_reply(&mut self, call: CallId) -> Option<Result<Vec<u8>, ExtensionError>> {
        let reply = self.calls.get_mut(&call)?.reply.take()?;
        self.calls.remove(&call);
        Some(reply)
    }
}

/// Host-global sequential runtime.
pub struct ExtensionRuntime<H: RuntimeExtension> {
    host: H,
    stack: Vec<Frame>,
    calls: BTreeMap<CallId, CallState>,
    tasks: BTreeMap<TaskId, HostTask>,
    completed: BTreeMap<TaskId, Result<Vec<u8>, ExtensionError>>,
    next_task: u64,
    next_call: u64,
}

impl<H: RuntimeExtension> ExtensionRuntime<H> {
    /// Creates an empty runtime.
    #[must_use]
    pub fn new(host: H) -> Self {
        Self {
            host,
            stack: Vec::new(),
            calls: BTreeMap::new(),
            tasks: BTreeMap::new(),
            completed: BTreeMap::new(),
            next_task: 0,
            next_call: 0,
        }
    }

    /// Returns the host bridge.
    #[must_use]
    pub const fn host(&self) -> &H {
        &self.host
    }

    /// Returns the host bridge mutably.
    pub fn host_mut(&mut self) -> &mut H {
        &mut self.host
    }

    /// Returns the execution stack for diagnostics.
    #[must_use]
    pub fn stack(&self) -> &[Frame] {
        &self.stack
    }

    /// Starts a root task and runs the call chain to completion.
    pub fn start_root(
        &mut self,
        extension: ExtensionKey,
        request: RuntimeRequest,
    ) -> Result<Vec<u8>, ExtensionError> {
        debug_assert!(
            self.stack.is_empty(),
            "root task started while a chain is active"
        );
        let task = self.start_task(extension, request, None)?;
        self.stack.push(Frame::Task(task));
        self.process();
        self.completed
            .remove(&task)
            .unwrap_or_else(|| Err(ExtensionError::new("root task did not complete")))
    }

    /// Runs the scheduler until the execution stack is empty.
    pub fn process(&mut self) {
        while let Some(frame) = self.stack.last().copied() {
            match frame {
                Frame::Call(call) => self.process_call(call),
                Frame::Task(task) => match self.poll_task(task) {
                    TaskPoll::Pending => {}
                    TaskPoll::Ready(reply) => self.finish_task(task, Ok(reply)),
                    TaskPoll::Error(error) => self.finish_task(task, Err(error)),
                },
            }
        }
    }

    /// Takes a completed call reply for `caller`.
    pub fn take_call_reply(
        &mut self,
        caller: TaskId,
        call: CallId,
    ) -> Option<Result<Vec<u8>, ExtensionError>> {
        let state = self.calls.get(&call)?;
        if state.caller != caller {
            return None;
        }
        let reply = state.reply.clone()?;
        self.calls.remove(&call);
        Some(reply)
    }

    /// Resolves point targets through the host bridge.
    pub fn targets(
        &mut self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Vec<RemoteTarget> {
        self.host.targets(point_id, trait_hash, abi_version)
    }

    fn next_task_id(&mut self) -> TaskId {
        let id = TaskId(self.next_task);
        self.next_task += 1;
        id
    }

    fn start_task(
        &mut self,
        extension: ExtensionKey,
        request: RuntimeRequest,
        caller_call: Option<CallId>,
    ) -> Result<TaskId, ExtensionError> {
        let id = self.next_task_id();
        let guest_task = self.host.start_task(extension, id, &request)?;
        self.tasks.insert(
            id,
            HostTask {
                extension,
                guest_task,
                caller_call,
            },
        );
        Ok(id)
    }

    fn process_call(&mut self, call: CallId) {
        let Some((extension, request)) = self.call_request(call) else {
            self.pop_call_frame(call);
            return;
        };
        match self.start_task(extension, request, Some(call)) {
            Ok(task) => {
                if self.stack.is_empty() {
                    self.stack.push(Frame::Task(task));
                } else if let Some(top) = self.stack.last_mut() {
                    *top = Frame::Task(task);
                }
            }
            Err(error) => {
                self.host.call_completed(call, &Err(error.clone()));
                if let Some(state) = self.calls.get_mut(&call) {
                    state.reply = Some(Err(error));
                }
                self.pop_call_frame(call);
            }
        }
    }

    fn call_request(&mut self, call: CallId) -> Option<(ExtensionKey, RuntimeRequest)> {
        let state = self.calls.get(&call)?;
        if state.reply.is_some() {
            return None;
        }
        Some((state.extension, state.request.clone()))
    }

    fn pop_call_frame(&mut self, call: CallId) {
        if self.stack.last().copied() == Some(Frame::Call(call)) {
            self.stack.pop();
        }
    }

    fn poll_task(&mut self, task: TaskId) -> TaskPoll {
        let Some((extension, guest_task)) = self.task_ids(task) else {
            return TaskPoll::Error(ExtensionError::new("scheduler task is missing"));
        };
        let Self {
            host,
            calls,
            stack,
            next_call,
            ..
        } = self;
        let mut sink = Sink {
            calls,
            stack,
            next_call,
            enqueued: 0,
        };
        let poll = host.poll_task(extension, guest_task, &mut sink);
        if poll == TaskPoll::Pending && sink.enqueued == 0 {
            return TaskPoll::Error(ExtensionError::new(
                "task returned Pending without enqueuing a call",
            ));
        }
        poll
    }

    fn task_ids(&self, task: TaskId) -> Option<(ExtensionKey, u64)> {
        let entry = self.tasks.get(&task)?;
        Some((entry.extension, entry.guest_task))
    }

    fn finish_task(&mut self, task: TaskId, reply: Result<Vec<u8>, ExtensionError>) {
        if self.stack.last().copied() == Some(Frame::Task(task)) {
            self.stack.pop();
        }
        let Some(entry) = self.tasks.remove(&task) else {
            return;
        };
        self.host.release_task(entry.extension, entry.guest_task);
        if let Some(call) = entry.caller_call {
            self.host.call_completed(call, &reply);
            if let Some(state) = self.calls.get_mut(&call) {
                state.reply = Some(reply);
            }
        } else {
            self.completed.insert(task, reply);
        }
    }
}
