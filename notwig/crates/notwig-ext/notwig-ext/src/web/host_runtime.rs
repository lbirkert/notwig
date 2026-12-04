use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use notwig_ext_api::{RemoteTarget, RuntimeRequest, TaskPoll};

use crate::call_state::HostCallState;
use crate::error::ExtensionError;
use crate::scheduler::{
    CallId, CallSink, ExtensionRuntime, HostExtension, TaskId, TaskPoll as SchedulerTaskPoll,
};
use crate::web::compiled::WebLoadedExtensions;
use crate::web::instance::WebExtensionInstance;

pub(crate) type WebRuntime = Arc<Mutex<ExtensionRuntime<WebSchedulerHost>>>;

pub(crate) fn new_web_runtime(
    loaded: Arc<WebLoadedExtensions>,
    calls: Arc<HostCallState>,
) -> WebRuntime {
    Arc::new(Mutex::new(ExtensionRuntime::new(WebSchedulerHost::new(
        loaded, calls,
    ))))
}

pub(crate) struct WebSchedulerHost {
    loaded: Arc<WebLoadedExtensions>,
    calls: Arc<HostCallState>,
    instances: BTreeMap<String, WebExtensionInstance>,
}

impl WebSchedulerHost {
    fn new(loaded: Arc<WebLoadedExtensions>, calls: Arc<HostCallState>) -> Self {
        Self {
            loaded,
            calls,
            instances: BTreeMap::new(),
        }
    }

    fn instance(&mut self, extension: &str) -> Result<&mut WebExtensionInstance, ExtensionError> {
        if !self.instances.contains_key(extension) {
            let loaded =
                self.loaded.by_id.get(extension).ok_or_else(|| {
                    ExtensionError::Abi(format!("unknown extension `{extension}`"))
                })?;
            let instance = WebExtensionInstance::instantiate_with_calls(
                &loaded.module,
                &loaded.manifest.id,
                Arc::clone(&self.calls),
            )?;
            self.instances.insert(extension.to_owned(), instance);
        }
        self.instances
            .get_mut(extension)
            .ok_or_else(|| ExtensionError::Abi(format!("unknown extension `{extension}`")))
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
                    TaskPoll::Error(notwig_ext_api::ExtensionError::new(format!(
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

impl HostExtension for WebSchedulerHost {
    fn start_task(
        &mut self,
        extension: &str,
        host_task: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, notwig_ext_api::ExtensionError> {
        self.instance(extension)
            .map_err(|error| notwig_ext_api::ExtensionError::new(error.to_string()))?
            .start_task(host_task.get(), request)
            .map_err(|error| notwig_ext_api::ExtensionError::new(error.to_string()))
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
            Ok(notwig_ext_api::TaskPoll::Pending) => SchedulerTaskPoll::Pending,
            Ok(notwig_ext_api::TaskPoll::Ready(bytes)) => SchedulerTaskPoll::Ready(bytes),
            Ok(notwig_ext_api::TaskPoll::Error(error)) => SchedulerTaskPoll::Error(error),
            Err(error) => {
                SchedulerTaskPoll::Error(notwig_ext_api::ExtensionError::new(error.to_string()))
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
        reply: &Result<Vec<u8>, notwig_ext_api::ExtensionError>,
    ) {
        self.calls
            .complete(call.get(), notwig_ext_api::TaskPoll::from(reply.clone()));
    }

    fn targets(&mut self, point_id: &str, trait_hash: u64, abi_version: u32) -> Vec<RemoteTarget> {
        self.calls.targets(point_id, trait_hash, abi_version)
    }
}
