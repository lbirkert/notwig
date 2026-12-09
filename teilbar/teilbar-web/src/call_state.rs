//! Host call table shared with browser WASM imports.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use teilbar_ext::{RemoteTarget, RuntimeCallRequest, TaskPoll};

#[derive(Debug, Clone)]
pub(crate) struct QueuedCall {
    pub(crate) call: u64,
    pub(crate) caller: u64,
    pub(crate) request: RuntimeCallRequest,
}

#[derive(Default)]
pub(crate) struct WebCallState {
    next: AtomicU64,
    requests: Mutex<Vec<QueuedCall>>,
    replies: Mutex<BTreeMap<u64, TaskPoll>>,
    targets: Mutex<BTreeMap<(String, u64, u32), Vec<RemoteTarget>>>,
}

impl WebCallState {
    pub(crate) fn start(&self, caller: u64, request: RuntimeCallRequest) -> u64 {
        let call = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(QueuedCall {
                call,
                caller,
                request,
            });
        call
    }

    pub(crate) fn poll(&self, call: u64) -> TaskPoll {
        self.replies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&call)
            .unwrap_or(TaskPoll::Pending)
    }

    pub(crate) fn take_requests(&self) -> Vec<QueuedCall> {
        std::mem::take(
            &mut *self
                .requests
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    pub(crate) fn complete(&self, call: u64, reply: TaskPoll) {
        self.replies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(call, reply);
    }

    pub(crate) fn set_targets(&self, point: &str, hash: u64, abi: u32, targets: Vec<RemoteTarget>) {
        self.targets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert((point.to_owned(), hash, abi), targets);
    }

    pub(crate) fn targets(&self, point: &str, hash: u64, abi: u32) -> Vec<RemoteTarget> {
        self.targets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&(point.to_owned(), hash, abi))
            .cloned()
            .unwrap_or_default()
    }
}
