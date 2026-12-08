#![allow(dead_code)]
//! Shared host call queue used by guest host imports.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use teilbar_ext::{RemoteTarget, RuntimeCallRequest, TaskPoll};

/// One call queued by a guest task.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct QueuedCall {
    pub(crate) call: u64,
    pub(crate) caller: u64,
    pub(crate) request: RuntimeCallRequest,
}

/// Host-side call table shared between guest imports and the runtime.
#[derive(Default)]
pub(crate) struct RuntimeCallState {
    next: AtomicU64,
    requests: Mutex<Vec<QueuedCall>>,
    replies: Mutex<BTreeMap<u64, TaskPoll>>,
    targets: Mutex<BTreeMap<(String, u64, u32), Vec<RemoteTarget>>>,
}

impl RuntimeCallState {
    /// Queues one call and returns its id.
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

    /// Polls one call reply.
    pub(crate) fn poll(&self, call: u64) -> TaskPoll {
        self.replies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&call)
            .unwrap_or(TaskPoll::Pending)
    }

    /// Drains queued calls for the scheduler.
    pub(crate) fn take_requests(&self) -> Vec<QueuedCall> {
        std::mem::take(
            &mut *self
                .requests
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Completes one call.
    pub(crate) fn complete(&self, call: u64, reply: TaskPoll) {
        self.replies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(call, reply);
    }

    /// Registers the targets of a point.
    #[allow(dead_code)]
    pub(crate) fn set_targets(
        &self,
        point_id: impl Into<String>,
        trait_hash: u64,
        abi_version: u32,
        targets: Vec<RemoteTarget>,
    ) {
        self.targets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert((point_id.into(), trait_hash, abi_version), targets);
    }

    /// Returns the targets of a point.
    pub(crate) fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Vec<RemoteTarget> {
        self.targets
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&(point_id.to_owned(), trait_hash, abi_version))
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> RuntimeCallRequest {
        RuntimeCallRequest {
            target: RemoteTarget::new("impl", 1),
            trait_hash: 1,
            abi_version: 2,
            method: "run".to_owned(),
            payload: Vec::new(),
        }
    }

    #[test]
    fn queues_and_completes_calls() {
        let state = RuntimeCallState::default();
        let call = state.start(7, request());
        assert_eq!(state.poll(call), TaskPoll::Pending);
        let queued = state.take_requests();
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].call, call);
        assert_eq!(queued[0].caller, 7);
        assert_eq!(queued[0].request.method, "run");
        state.complete(call, TaskPoll::Ready(vec![1]));
        assert_eq!(state.poll(call), TaskPoll::Ready(vec![1]));
    }

    #[test]
    fn stores_targets() {
        let state = RuntimeCallState::default();
        state.set_targets("point", 1, 2, vec![RemoteTarget::new("implementation", 1)]);
        assert_eq!(state.targets("point", 1, 2).len(), 1);
        assert_eq!(state.targets("point", 1, 3), Vec::new());
    }
}
