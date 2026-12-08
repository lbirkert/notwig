//! Runtime bridge from the scheduler to loaded extension entrypoints.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use teilbar_ext::{RemoteTarget, RuntimeRequest, TaskPoll};

use crate::call_state::RuntimeCallState;
use crate::compiled::LoadedExtensions;
use crate::entrypoint::Entrypoint;
use crate::error::ExtensionError;
use crate::scheduler::{
    CallId, CallSink, ExtensionKey, ExtensionRuntime, RuntimeExtension, TaskId,
    TaskPoll as SchedulerTaskPoll,
};

/// Shared runtime scheduler.
pub(crate) type SharedRuntime = Arc<Mutex<ExtensionRuntime<SchedulerRuntime>>>;

/// Creates the shared runtime scheduler for one loaded extension set.
pub(crate) fn new_runtime_bridge(
    loaded: Arc<LoadedExtensions>,
    calls: Arc<RuntimeCallState>,
    entrypoints: BTreeMap<ExtensionKey, Box<dyn Entrypoint>>,
) -> SharedRuntime {
    Arc::new(Mutex::new(ExtensionRuntime::new(SchedulerRuntime::new(
        loaded,
        calls,
        entrypoints,
    ))))
}

/// Bridge that owns stable extension entrypoints for the scheduler.
pub(crate) struct SchedulerRuntime {
    loaded: Arc<LoadedExtensions>,
    calls: Arc<RuntimeCallState>,
    entrypoints: BTreeMap<ExtensionKey, Box<dyn Entrypoint>>,
}

impl SchedulerRuntime {
    fn new(
        loaded: Arc<LoadedExtensions>,
        calls: Arc<RuntimeCallState>,
        entrypoints: BTreeMap<ExtensionKey, Box<dyn Entrypoint>>,
    ) -> Self {
        Self {
            loaded,
            calls,
            entrypoints,
        }
    }

    fn entrypoint(
        &mut self,
        key: ExtensionKey,
    ) -> Result<&mut (dyn Entrypoint + '_), ExtensionError> {
        self.entrypoints
            .get_mut(&key)
            .map(|entry| &mut **entry as &mut dyn Entrypoint)
            .ok_or_else(|| ExtensionError::Abi(format!("unknown extension {}", key.get())))
    }

    pub(crate) fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let keys: Vec<ExtensionKey> = self.entrypoints.keys().copied().collect();
        for key in keys {
            self.entrypoint(key)?.update_assets(bytes)?;
        }
        Ok(())
    }

    fn drain_calls(&mut self, calls: &mut dyn CallSink) {
        for queued in self.calls.take_requests() {
            let Some(extension) = self
                .loaded
                .by_implementation
                .get(&queued.request.target.implementation_id)
                .copied()
            else {
                self.calls.complete(
                    queued.call,
                    TaskPoll::Error(teilbar_ext::ExtensionError::new(format!(
                        "no extension owns implementation `{}`",
                        queued.request.target.implementation_id
                    ))),
                );
                continue;
            };
            let req = queued.request;
            calls.enqueue_at(
                CallId::from_raw(queued.call),
                TaskId::from_raw(queued.caller),
                extension,
                RuntimeRequest {
                    target: req.target,
                    trait_hash: req.trait_hash,
                    abi_version: req.abi_version,
                    method: req.method,
                    payload: req.payload,
                },
            );
        }
    }
}

impl RuntimeExtension for SchedulerRuntime {
    fn start_task(
        &mut self,
        extension: ExtensionKey,
        task: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, teilbar_ext::ExtensionError> {
        self.entrypoint(extension)
            .map_err(|error| teilbar_ext::ExtensionError::new(error.to_string()))?
            .start_task(task.get(), request)
            .map_err(|error| teilbar_ext::ExtensionError::new(error.to_string()))
    }

    fn poll_task(
        &mut self,
        extension: ExtensionKey,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> SchedulerTaskPoll {
        let poll = match self.entrypoint(extension) {
            Ok(entrypoint) => entrypoint.poll_task(guest_task),
            Err(error) => Err(error),
        };
        self.drain_calls(calls);
        match poll {
            Ok(TaskPoll::Pending) => SchedulerTaskPoll::Pending,
            Ok(TaskPoll::Ready(bytes)) => SchedulerTaskPoll::Ready(bytes),
            Ok(TaskPoll::Error(error)) => SchedulerTaskPoll::Error(error),
            Err(error) => {
                SchedulerTaskPoll::Error(teilbar_ext::ExtensionError::new(error.to_string()))
            }
        }
    }

    fn release_task(&mut self, extension: ExtensionKey, guest_task: u64) {
        if let Ok(entrypoint) = self.entrypoint(extension) {
            entrypoint.release_task(guest_task);
        }
    }

    fn call_completed(
        &mut self,
        call: CallId,
        reply: &Result<Vec<u8>, teilbar_ext::ExtensionError>,
    ) {
        self.calls
            .complete(call.get(), TaskPoll::from(reply.clone()));
    }

    fn targets(&mut self, point_id: &str, hash: u64, abi: u32) -> Vec<RemoteTarget> {
        self.calls.targets(point_id, hash, abi)
    }
}
