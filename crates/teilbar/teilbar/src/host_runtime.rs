//! Host bridge from the scheduler to loaded extension instances.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use teilbar_ext::{ExtensionStatus, RemoteTarget, RuntimeRequest, TaskPoll};

use crate::call_state::HostCallState;
use crate::compiled::LoadedExtensions;
use crate::error::ExtensionError;
use crate::instance::ExtensionInstance;
use crate::scheduler::{
    CallId, CallSink, ExtensionRuntime, HostExtension, TaskId, TaskPoll as SchedulerTaskPoll,
};

/// Shared host scheduler.
pub(crate) type HostRuntime = Arc<Mutex<ExtensionRuntime<SchedulerHost>>>;

/// Creates the host-global scheduler for one loaded extension set.
pub(crate) fn new_host_runtime(
    loaded: Arc<LoadedExtensions>,
    calls: Arc<HostCallState>,
) -> HostRuntime {
    Arc::new(Mutex::new(ExtensionRuntime::new(SchedulerHost::new(
        loaded, calls,
    ))))
}

/// Bridge that owns stable extension instances for the scheduler.
pub(crate) struct SchedulerHost {
    loaded: Arc<LoadedExtensions>,
    calls: Arc<HostCallState>,
    instances: BTreeMap<String, ExtensionInstance>,
}

impl SchedulerHost {
    fn new(loaded: Arc<LoadedExtensions>, calls: Arc<HostCallState>) -> Self {
        Self {
            loaded,
            calls,
            instances: BTreeMap::new(),
        }
    }

    fn instance(&mut self, extension: &str) -> Result<&mut ExtensionInstance, ExtensionError> {
        if !self.instances.contains_key(extension) {
            let loaded =
                self.loaded.by_id.get(extension).ok_or_else(|| {
                    ExtensionError::Abi(format!("unknown extension `{extension}`"))
                })?;
            let runtime = loaded
                .runtime
                .as_ref()
                .ok_or_else(|| ExtensionError::Disabled(loaded.manifest.id.clone()))?;
            let instance = ExtensionInstance::instantiate_with_calls(
                runtime,
                &self.loaded.engines,
                &loaded.manifest.id,
                Arc::clone(&self.calls),
            )?;
            self.instances.insert(extension.to_owned(), instance);
        }
        self.instances
            .get_mut(extension)
            .ok_or_else(|| ExtensionError::Abi(format!("unknown extension `{extension}`")))
    }

    pub(crate) fn update_assets(&mut self, bytes: &[u8]) -> Result<(), ExtensionError> {
        let ids: Vec<String> = self
            .loaded
            .by_id
            .iter()
            .filter(|(_, extension)| {
                extension.status == ExtensionStatus::Loaded && extension.runtime.is_some()
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            let instance = self.instance(&id)?;
            match instance.update_assets(bytes) {
                Ok(()) => {}
                Err(ExtensionError::MissingExport(name)) if name == "teilbar_ext_update_assets" => {
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn drain_calls(&mut self, calls: &mut dyn CallSink) {
        for queued in self.calls.take_requests() {
            let Some(extension) = self
                .loaded
                .by_implementation
                .get(&queued.request.target.implementation_id)
                .cloned()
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
            let request = RuntimeRequest {
                target: queued.request.target,
                trait_hash: queued.request.trait_hash,
                abi_version: queued.request.abi_version,
                method: queued.request.method,
                payload: queued.request.payload,
            };
            calls.enqueue_at(
                CallId::from_raw(queued.call),
                TaskId::from_raw(queued.caller),
                &extension,
                request,
            );
        }
    }
}

impl HostExtension for SchedulerHost {
    fn start_task(
        &mut self,
        extension: &str,
        host_task: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, teilbar_ext::ExtensionError> {
        self.instance(extension)
            .map_err(|error| teilbar_ext::ExtensionError::new(error.to_string()))?
            .start_task(host_task.get(), request)
            .map_err(|error| teilbar_ext::ExtensionError::new(error.to_string()))
    }

    fn poll_task(
        &mut self,
        extension: &str,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> SchedulerTaskPoll {
        let poll = match self.instance(extension) {
            Ok(instance) => instance.poll_task(guest_task),
            Err(error) => Err(error),
        };
        self.drain_calls(calls);
        match poll {
            Ok(teilbar_ext::TaskPoll::Pending) => SchedulerTaskPoll::Pending,
            Ok(teilbar_ext::TaskPoll::Ready(bytes)) => SchedulerTaskPoll::Ready(bytes),
            Ok(teilbar_ext::TaskPoll::Error(error)) => SchedulerTaskPoll::Error(error),
            Err(error) => {
                SchedulerTaskPoll::Error(teilbar_ext::ExtensionError::new(error.to_string()))
            }
        }
    }

    fn release_task(&mut self, extension: &str, guest_task: u64) {
        if let Some(instance) = self.instances.get_mut(extension) {
            instance.release_task(guest_task);
        }
    }

    fn call_completed(
        &mut self,
        call: CallId,
        reply: &Result<Vec<u8>, teilbar_ext::ExtensionError>,
    ) {
        self.calls
            .complete(call.get(), teilbar_ext::TaskPoll::from(reply.clone()));
    }

    fn targets(&mut self, point_id: &str, trait_hash: u64, abi_version: u32) -> Vec<RemoteTarget> {
        self.calls.targets(point_id, trait_hash, abi_version)
    }
}
