//! Browser-side runtime built on the shared Teilbar typed-call scheduler.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll, Waker};

use teilbar::scheduler::{
    CallId, CallSink, ExtensionKey, ExtensionRuntime, RuntimeExtension, TaskId,
    TaskPoll as SchedPoll,
};
use teilbar_ext::{
    ExtensionCallTrace, ExtensionContext, ExtensionError, RemoteTarget, RuntimeCallRequest,
    RuntimeCalls, RuntimeRequest, StateStore, TaskPoll,
};

use crate::WebError;
use crate::call_state::{QueuedCall, WebCallState};
use crate::instance::WebInstance;

/// Source used to instantiate one WASM extension.
pub struct WebSource {
    name: String,
    bytes: Vec<u8>,
}

/// Builds a browser runtime from WASM module bytes.
#[derive(Default)]
pub struct WebRuntimeBuilder {
    sources: Vec<WebSource>,
    calls: Arc<WebCallState>,
    state: StateStore,
    next_key: u64,
}

impl WebRuntimeBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one WASM extension with a stable pack name.
    #[must_use]
    pub fn add_wasm_bytes(mut self, name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        self.sources.push(WebSource {
            name: name.into(),
            bytes: bytes.into(),
        });
        self
    }

    /// Publishes a host value that extensions can access through `ExtensionContext::state`.
    #[must_use]
    pub fn with_state<T: teilbar_ext::ExtensionState>(self, value: T) -> Self {
        self.state.set(value);
        self
    }

    /// Instantiates every source and resolves its registrations.
    pub fn build(mut self) -> Result<WebRuntime, WebError> {
        self.sources
            .sort_by(|left, right| left.name.cmp(&right.name));
        let mut instances: Vec<(ExtensionKey, u32)> = Vec::new();
        let mut by_implementation = BTreeMap::new();
        let mut targets: BTreeMap<(String, u64, u32), Vec<RemoteTarget>> = BTreeMap::new();
        let mut devices: BTreeMap<String, WebDevice> = BTreeMap::new();

        for source in self.sources {
            let key = ExtensionKey::from_raw(self.next_key);
            self.next_key += 1;
            let id = key.get().to_string();
            let instance = WebInstance::instantiate(&source.bytes, &id, Arc::clone(&self.calls))?;
            let shared = Rc::new(RefCell::new(instance));
            let instance_key = register_instance(Rc::clone(&shared));
            {
                let mut instance = shared.borrow_mut();
                if let Some(registrations) = instance.registrations()? {
                    for typed in registrations.typed_interfaces {
                        by_implementation.insert(typed.implementation_id.clone(), key);
                        targets
                            .entry((typed.point, typed.hash, typed.abi_version))
                            .or_default()
                            .push(RemoteTarget::new(typed.implementation_id, 1));
                    }
                }
                for type_id in instance.device_types()? {
                    let descriptor = instance.device_descriptor(&type_id)?;
                    let handle = instance.device_create(&type_id)?;
                    devices.insert(
                        type_id.clone(),
                        WebDevice {
                            key: instance_key,
                            handle,
                            type_id,
                            descriptor,
                        },
                    );
                }
            }
            instances.push((key, instance_key));
        }

        for ((point, hash, abi), entries) in &targets {
            self.calls.set_targets(point, *hash, *abi, entries.clone());
        }

        let trace = Arc::new(ExtensionCallTrace::default());
        let calls: Arc<dyn RuntimeCalls> = Arc::new(HostCalls {
            state: Arc::clone(&self.calls),
            trace: Arc::clone(&trace),
            shared_state: self.state.clone(),
        });
        Ok(WebRuntime {
            calls,
            call_state: self.calls,
            trace,
            shared_state: self.state,
            instances,
            by_implementation,
            targets,
            devices,
        })
    }
}

thread_local! {
    static INSTANCES: RefCell<BTreeMap<u32, Rc<RefCell<WebInstance>>>> =
        const { RefCell::new(BTreeMap::new()) };
}

static NEXT_DEVICE_KEY: AtomicU32 = AtomicU32::new(1);

/// Registers one instance and returns a stable, thread-local key.
fn register_instance(instance: Rc<RefCell<WebInstance>>) -> u32 {
    let key = NEXT_DEVICE_KEY.fetch_add(1, Ordering::Relaxed);
    INSTANCES.with(|instances| {
        instances.borrow_mut().insert(key, instance);
    });
    key
}

fn with_instance<T>(key: u32, f: impl FnOnce(&mut WebInstance) -> T) -> T {
    INSTANCES.with(|instances| {
        let instances = instances.borrow();
        let instance = instances
            .get(&key)
            .expect("browser extension instance")
            .clone();
        f(&mut instance.borrow_mut())
    })
}

/// One device instance inside a browser extension.
///
/// JS objects stay in a thread-local registry so this handle is `Send + Sync`.
#[derive(Clone)]
pub struct WebDevice {
    key: u32,
    handle: u32,
    type_id: String,
    descriptor: Vec<u8>,
}

impl WebDevice {
    fn with_instance<T>(&self, f: impl FnOnce(&mut WebInstance) -> T) -> T {
        INSTANCES.with(|instances| {
            let instances = instances.borrow();
            let instance = instances
                .get(&self.key)
                .expect("browser device instance")
                .clone();
            f(&mut instance.borrow_mut())
        })
    }
}

impl WebDevice {
    /// Returns the host-defined descriptor bytes.
    #[must_use]
    pub fn descriptor(&self) -> &[u8] {
        &self.descriptor
    }

    /// Returns the stable device type id.
    #[must_use]
    pub fn type_id(&self) -> &str {
        &self.type_id
    }

    pub fn prepare(&self, sample_rate: u32, block_size: u32) -> Result<(), WebError> {
        self.with_instance(|instance| instance.device_prepare(self.handle, sample_rate, block_size))
    }

    pub fn set_param(&self, id: u64, value: f32) -> Result<(), WebError> {
        self.with_instance(|instance| instance.device_set_param(self.handle, id, value))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &self,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), WebError> {
        self.with_instance(|instance| {
            instance.device_process(
                self.handle,
                frames,
                channels,
                samples,
                events,
                sample_position,
            )
        })
    }

    pub fn latency(&self) -> Result<u32, WebError> {
        self.with_instance(|instance| instance.device_latency(self.handle))
    }
}

struct HostCalls {
    state: Arc<WebCallState>,
    trace: Arc<ExtensionCallTrace>,
    shared_state: StateStore,
}

impl RuntimeCalls for HostCalls {
    fn call_start(
        &self,
        caller: u64,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<u64, ExtensionError> {
        let request = RuntimeCallRequest {
            target: target.clone(),
            trait_hash,
            abi_version,
            method: method.to_owned(),
            payload: payload.to_vec(),
        };
        Ok(self.state.start(caller, request))
    }

    fn call_poll(&self, call: u64) -> TaskPoll {
        self.state.poll(call)
    }

    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        Ok(self.state.targets(point_id, trait_hash, abi_version))
    }

    fn call_trace(&self) -> Option<Arc<ExtensionCallTrace>> {
        Some(Arc::clone(&self.trace))
    }

    fn state_store(&self) -> Option<&StateStore> {
        Some(&self.shared_state)
    }
}

/// Loaded browser extension runtime.
pub struct WebRuntime {
    calls: Arc<dyn RuntimeCalls>,
    call_state: Arc<WebCallState>,
    trace: Arc<ExtensionCallTrace>,
    shared_state: StateStore,
    instances: Vec<(ExtensionKey, u32)>,
    by_implementation: BTreeMap<String, ExtensionKey>,
    targets: BTreeMap<(String, u64, u32), Vec<RemoteTarget>>,
    devices: BTreeMap<String, WebDevice>,
}

impl WebRuntime {
    /// Creates a builder.
    #[must_use]
    pub fn builder() -> WebRuntimeBuilder {
        WebRuntimeBuilder::new()
    }

    /// Returns a root context for typed calls into browser extensions.
    #[must_use]
    pub fn context(&self) -> ExtensionContext {
        ExtensionContext::new(0, Arc::clone(&self.calls), 1)
    }

    /// Returns the shared per-frame extension call trace.
    #[must_use]
    pub fn call_trace(&self) -> Arc<ExtensionCallTrace> {
        Arc::clone(&self.trace)
    }

    /// Returns the host-owned state table shared with extensions.
    #[must_use]
    pub fn shared_state(&self) -> &StateStore {
        &self.shared_state
    }

    /// Returns the active targets of a typed point.
    #[must_use]
    pub fn targets(&self, point: &str, hash: u64, abi: u32) -> Vec<RemoteTarget> {
        self.targets
            .get(&(point.to_owned(), hash, abi))
            .cloned()
            .unwrap_or_default()
    }

    /// Returns all device descriptors contributed by browser packs.
    #[must_use]
    pub fn devices(&self) -> Vec<(String, Vec<u8>)> {
        self.devices
            .values()
            .map(|device| (device.type_id.clone(), device.descriptor.clone()))
            .collect()
    }

    /// Returns one device by stable type id.
    #[must_use]
    pub fn device(&self, type_id: &str) -> Option<&WebDevice> {
        self.devices.get(type_id)
    }

    /// Sends host UI asset bytes to every loaded extension.
    pub fn update_assets(&self, bytes: &[u8]) -> Result<(), WebError> {
        for (_, key) in &self.instances {
            with_instance(*key, |instance| instance.update_assets(bytes))?;
        }
        Ok(())
    }

    /// Destroys the guest instance for one device type.
    pub fn destroy_device(&mut self, type_id: &str) {
        if let Some(device) = self.devices.remove(type_id) {
            let handle = device.handle;
            device.with_instance(|instance| instance.device_destroy(handle));
            INSTANCES.with(|instances| {
                instances.borrow_mut().remove(&device.key);
            });
        }
    }

    /// Drives a typed call to completion, pumping guest tasks and host calls.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        let mut future: Pin<Box<F>> = Box::pin(future);
        let waker = Waker::noop();
        let mut context = Context::from_waker(waker);
        let host = WebExtensionRuntime {
            instances: self.instances.iter().copied().collect(),
            calls: Arc::clone(&self.call_state),
            by_implementation: self.by_implementation.clone(),
        };
        let mut scheduler = ExtensionRuntime::new(host);
        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => {
                    for queued in self.call_state.take_requests() {
                        let reply = dispatch(&mut scheduler, queued);
                        self.call_state.complete(reply.0, reply.1);
                    }
                }
            }
        }
    }
}

fn dispatch(
    scheduler: &mut ExtensionRuntime<WebExtensionRuntime>,
    queued: QueuedCall,
) -> (u64, TaskPoll) {
    let Some(extension) = scheduler
        .host()
        .by_implementation
        .get(&queued.request.target.implementation_id)
        .copied()
    else {
        return (
            queued.call,
            TaskPoll::Error(ExtensionError::new(format!(
                "no extension owns implementation `{}`",
                queued.request.target.implementation_id
            ))),
        );
    };
    let request = RuntimeRequest {
        target: queued.request.target,
        trait_hash: queued.request.trait_hash,
        abi_version: queued.request.abi_version,
        method: queued.request.method,
        payload: queued.request.payload,
    };
    let reply = scheduler.start_root(extension, request);
    (queued.call, TaskPoll::from(reply))
}

struct WebExtensionRuntime {
    instances: BTreeMap<ExtensionKey, u32>,
    calls: Arc<WebCallState>,
    by_implementation: BTreeMap<String, ExtensionKey>,
}

impl RuntimeExtension for WebExtensionRuntime {
    fn start_task(
        &mut self,
        extension: ExtensionKey,
        task: TaskId,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let key = *self
            .instances
            .get(&extension)
            .ok_or_else(|| ExtensionError::new("unknown extension"))?;
        with_instance(key, |instance| instance.start_task(task.get(), request))
            .map_err(|error| ExtensionError::new(error.to_string()))
    }

    fn poll_task(
        &mut self,
        extension: ExtensionKey,
        guest_task: u64,
        calls: &mut dyn CallSink,
    ) -> SchedPoll {
        let poll = self
            .instances
            .get(&extension)
            .copied()
            .ok_or_else(|| WebError::new("unknown extension"))
            .and_then(|key| with_instance(key, |instance| instance.poll_task(guest_task)));
        for queued in self.calls.take_requests() {
            let Some(owner) = self
                .by_implementation
                .get(&queued.request.target.implementation_id)
                .copied()
            else {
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
                owner,
                request,
            );
        }
        match poll {
            Ok(TaskPoll::Pending) => SchedPoll::Pending,
            Ok(TaskPoll::Ready(bytes)) => SchedPoll::Ready(bytes),
            Ok(TaskPoll::Error(error)) => SchedPoll::Error(error),
            Err(error) => SchedPoll::Error(ExtensionError::new(error.to_string())),
        }
    }

    fn release_task(&mut self, extension: ExtensionKey, guest_task: u64) {
        if let Some(key) = self.instances.get(&extension) {
            with_instance(*key, |instance| instance.release_task(guest_task));
        }
    }

    fn call_completed(&mut self, call: CallId, reply: &Result<Vec<u8>, ExtensionError>) {
        self.calls
            .complete(call.get(), TaskPoll::from(reply.clone()));
    }

    fn targets(&mut self, point_id: &str, hash: u64, abi: u32) -> Vec<RemoteTarget> {
        self.calls.targets(point_id, hash, abi)
    }
}
