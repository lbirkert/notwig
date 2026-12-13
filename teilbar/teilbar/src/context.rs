//! Root context for calling extensions from host code.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use teilbar_ext::{
    DeviceDescriptor, DeviceExtension, Extension, ExtensionCallTrace, ExtensionContext,
    ExtensionError, MessageBus, RemoteTarget, RuntimeCalls, RuntimeRequest, SharedDevice,
    SharedState, TaskPoll,
};

use crate::call_state::RuntimeCallState;
use crate::scheduler::ExtensionKey;

/// Routes calls made through a host-owned root context.
///
/// Internal extensions are invoked directly, without an ABI hop or scheduler
/// suspension. Calls to WASM and native packs are queued and driven by
/// `Runtime::block_on`.
pub(crate) struct RuntimeContextCalls {
    calls: Arc<RuntimeCallState>,
    by_implementation: BTreeMap<String, ExtensionKey>,
    internal: BTreeMap<ExtensionKey, Arc<Extension>>,
    replies: Mutex<BTreeMap<u64, TaskPoll>>,
    external: Mutex<Vec<(u64, ExtensionKey, RuntimeRequest)>>,
    internal_ids: Mutex<BTreeSet<u64>>,
    next_call: AtomicU64,
    self_calls: OnceLock<Arc<dyn RuntimeCalls>>,
    external_devices: Mutex<BTreeMap<String, SharedDevice>>,
    state: SharedState,
    trace: Arc<ExtensionCallTrace>,
    messages: Arc<MessageBus>,
}

impl RuntimeContextCalls {
    pub(crate) fn new(
        calls: Arc<RuntimeCallState>,
        by_implementation: BTreeMap<String, ExtensionKey>,
        internal: BTreeMap<ExtensionKey, Arc<Extension>>,
        state: SharedState,
    ) -> Self {
        Self {
            calls,
            by_implementation,
            internal,
            replies: Mutex::new(BTreeMap::new()),
            external: Mutex::new(Vec::new()),
            internal_ids: Mutex::new(BTreeSet::new()),
            next_call: AtomicU64::new(0),
            self_calls: OnceLock::new(),
            external_devices: Mutex::new(BTreeMap::new()),
            state,
            trace: Arc::new(ExtensionCallTrace::default()),
            messages: Arc::new(MessageBus::default()),
        }
    }

    pub(crate) fn trace(&self) -> Arc<ExtensionCallTrace> {
        Arc::clone(&self.trace)
    }

    /// Returns the state table shared with extensions.
    #[must_use]
    pub(crate) fn shared_state(&self) -> &SharedState {
        &self.state
    }

    /// Installs the self-reference used to build task contexts for internal calls.
    pub(crate) fn install_self(self: &Arc<Self>) {
        let _ = self.self_calls.set(self.clone());
    }

    /// Installs devices contributed by loaded WASM and native packs.
    pub(crate) fn set_external_devices(&self, devices: BTreeMap<String, SharedDevice>) {
        *self
            .external_devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = devices;
    }

    /// Returns all registered device descriptors.
    pub(crate) fn device_descriptors(&self) -> Vec<DeviceDescriptor> {
        let mut descriptors: Vec<DeviceDescriptor> = self
            .internal
            .values()
            .flat_map(|extension| extension.device_descriptors())
            .collect();
        descriptors.extend(
            self.external_devices
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .iter()
                .map(|(type_id, device)| DeviceDescriptor {
                    type_id: type_id.clone(),
                    descriptor: device
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .descriptor(),
                }),
        );
        descriptors
    }

    /// Returns a registered device instance by type id.
    pub(crate) fn device_instance(
        &self,
        type_id: &str,
    ) -> Option<std::sync::Arc<std::sync::Mutex<Box<dyn DeviceExtension>>>> {
        self.internal
            .values()
            .find_map(|extension| extension.device_instance(type_id))
            .or_else(|| {
                self.external_devices
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get(type_id)
                    .cloned()
            })
    }

    /// Takes pending calls that must run through the scheduler.
    pub(crate) fn take_external(&self) -> Vec<(u64, ExtensionKey, RuntimeRequest)> {
        std::mem::take(
            &mut *self
                .external
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }

    /// Stores the reply for an externally driven call.
    pub(crate) fn complete(&self, call: u64, reply: TaskPoll) {
        self.replies
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(call, reply);
    }
}

impl RuntimeCalls for RuntimeContextCalls {
    fn call_start(
        &self,
        _caller: u64,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<u64, ExtensionError> {
        let call = self.next_call.fetch_add(1, Ordering::Relaxed) + 1;
        let request = RuntimeRequest {
            target: target.clone(),
            trait_hash,
            abi_version,
            method: method.to_owned(),
            payload: payload.to_vec(),
        };

        let Some(key) = self
            .by_implementation
            .get(&target.implementation_id)
            .copied()
        else {
            return Err(ExtensionError::new(format!(
                "no extension owns implementation `{}`",
                target.implementation_id
            )));
        };

        if let Some(extension) = self.internal.get(&key) {
            let cx = ExtensionContext::new(
                call,
                self.self_calls
                    .get()
                    .cloned()
                    .expect("root context is installed"),
                request.target.generation,
            );
            let result = extension
                .invoke_with_task(&request, cx)
                .into_result()
                .map_err(|error| {
                    ExtensionError::new(format!("internal call failed: {}", error.message))
                });
            self.replies
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(call, TaskPoll::from(result));
            self.internal_ids
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(call);
            return Ok(call);
        }

        self.external
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((call, key, request));
        Ok(call)
    }

    fn call_poll(&self, call: u64) -> TaskPoll {
        let internal = self
            .internal_ids
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&call);
        if internal {
            return self
                .replies
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(&call)
                .unwrap_or(TaskPoll::Pending);
        }
        self.calls.poll(call)
    }

    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        Ok(self.calls.targets(point_id, trait_hash, abi_version))
    }
    fn state(&self, type_id: std::any::TypeId) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        self.state.get_erased(type_id)
    }

    fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        Some(self.trace())
    }

    fn messages(&self) -> Option<Arc<MessageBus>> {
        Some(Arc::clone(&self.messages))
    }
}
