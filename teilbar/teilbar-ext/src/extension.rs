use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::task::{Context, Poll, Waker};

use crate::abi::{pack_ptr_len, packed_pointer};
use crate::extension_point::ExtensionPoint;
use crate::registration::{ExtensionPointDescriptor, PackRegistrations, TypedInterfaceDescriptor};
use crate::registry::RegistryContext;
use crate::rpc::{
    ErasedExtensionInstance, ExtensionError, RegistrationError, RemoteTarget, RpcTransport,
    SharedRpcTransport,
};
use crate::runtime::{RuntimeRequest, RuntimeResponse};
use crate::state::{ExtensionState, StateStore};
use crate::task::{ExtensionContext, RuntimeCalls, TaskPoll};

/// Extension runtime shared by the generated ABI exports.
pub struct Extension {
    extension_points: BTreeMap<String, ExtensionPointDescriptor>,
    typed_extensions: BTreeMap<String, BTreeMap<String, Box<dyn ErasedExtensionInstance>>>,
    key_families: BTreeMap<String, BTreeSet<String>>,
    registration_error: Option<String>,
    transport: OnceLock<SharedRpcTransport>,
    last_registration_bytes: Mutex<Vec<u8>>,
    last_invoke_bytes: Mutex<Vec<u8>>,
    host_calls: OnceLock<Arc<dyn RuntimeCalls>>,
    tasks: Mutex<BTreeMap<u64, GuestTask>>,
    last_task_bytes: Mutex<Vec<u8>>,
    add_points: BTreeSet<String>,
    replace_points: BTreeSet<String>,
    required_points: BTreeSet<String>,
    devices: Mutex<crate::DeviceTable>,
    dependencies: BTreeSet<String>,
    states: BTreeMap<String, StateFactory>,
    next_task: AtomicU64,
    next_implementation: AtomicU64,
    self_weak: OnceLock<Weak<Extension>>,
}

type TaskReply = Result<Vec<u8>, ExtensionError>;
type GuestTask = Pin<Box<dyn Future<Output = TaskReply> + Send + 'static>>;
type StateFactory = Arc<dyn Fn() -> Box<dyn Any + Send + Sync> + Send + Sync>;

impl Extension {
    /// Creates an empty extension runtime.
    #[must_use]
    pub fn new() -> Self {
        Self {
            extension_points: BTreeMap::new(),
            typed_extensions: BTreeMap::new(),
            key_families: BTreeMap::new(),
            registration_error: None,
            transport: OnceLock::new(),
            last_registration_bytes: Mutex::new(Vec::new()),
            last_invoke_bytes: Mutex::new(Vec::new()),
            host_calls: OnceLock::new(),
            tasks: Mutex::new(BTreeMap::new()),
            last_task_bytes: Mutex::new(Vec::new()),
            add_points: BTreeSet::new(),
            replace_points: BTreeSet::new(),
            required_points: BTreeSet::new(),
            devices: Mutex::new(BTreeMap::new()),
            dependencies: BTreeSet::new(),
            states: BTreeMap::new(),
            next_task: AtomicU64::new(0),
            next_implementation: AtomicU64::new(0),
            self_weak: OnceLock::new(),
        }
    }

    /// Wraps this runtime in an `Arc` and records a weak self-reference.
    ///
    /// The weak self-reference lets contexts dispatch local implementations
    /// without creating an ownership cycle through stored tasks.
    #[must_use]
    pub fn into_shared(self) -> Arc<Self> {
        let extension = Arc::new(self);
        let _ = extension.self_weak.set(Arc::downgrade(&extension));
        extension
    }

    /// Creates a root context that dispatches local implementations directly
    /// and falls back to `calls` for remote targets.
    #[must_use]
    pub fn root_cx(
        self: &Arc<Self>,
        calls: Arc<dyn RuntimeCalls>,
        generation: u64,
    ) -> ExtensionContext {
        ExtensionContext::with_local(0, calls, Arc::downgrade(self), generation)
    }

    /// Declares one shared state value owned by this pack.
    pub fn define_state<T>(&mut self)
    where
        T: ExtensionState + Default,
    {
        self.states
            .entry(T::state_id().to_owned())
            .or_insert_with(|| Arc::new(|| Box::new(T::default()) as Box<dyn Any + Send + Sync>));
    }

    /// Inserts declared defaults into a host store without replacing host values.
    pub fn initialize_states(&self, store: &StateStore) {
        for (id, factory) in &self.states {
            if !store.contains_id(id) {
                store.insert_erased(id.clone(), factory());
            }
        }
    }

    /// Registers one typed implementation on `point`.
    ///
    /// The implementation id is generated from the point id and a
    /// monotonically increasing counter. Registering the same point twice
    /// therefore creates two distinct targets.
    pub fn register_extension<P, I>(
        &mut self,
        point: P,
        instance: I,
    ) -> Result<(), RegistrationError>
    where
        P: ExtensionPoint,
        I: Into<P::Instance<I>>,
        P::Instance<I>: ErasedExtensionInstance + 'static,
    {
        let index = self.next_implementation.fetch_add(1, Ordering::Relaxed) + 1;
        let implementation_id = format!("{}#{index}", std::any::type_name::<I>());
        self.register_extension_with_id(point, implementation_id, instance)
    }

    /// Registers one typed implementation under an explicit stable id.
    ///
    /// Returns an error instead of replacing an existing implementation when
    /// the id is already registered on the point.
    pub fn register_extension_with_id<P, I>(
        &mut self,
        point: P,
        implementation_id: impl Into<String>,
        instance: I,
    ) -> Result<(), RegistrationError>
    where
        P: ExtensionPoint,
        I: Into<P::Instance<I>>,
        P::Instance<I>: ErasedExtensionInstance + 'static,
    {
        let implementation_id = implementation_id.into();
        let point_id = point.target_id();
        let entries = self.typed_extensions.entry(point_id.clone()).or_default();
        if P::all_target_id().is_some() && !entries.is_empty() {
            return Err(RegistrationError::new(format!(
                "duplicate extension key on {point_id}"
            )));
        }
        if entries.contains_key(&implementation_id) {
            return Err(RegistrationError::new(format!(
                "duplicate implementation id `{implementation_id}` on point {point_id}"
            )));
        }
        let instance: P::Instance<I> = instance.into();
        entries.insert(implementation_id, Box::new(instance));
        if let Some(family) = P::all_target_id() {
            self.key_families
                .entry(family)
                .or_default()
                .insert(point_id);
        }
        Ok(())
    }

    /// Records that `point_id` belongs to the key family `family`.
    pub(crate) fn register_key_family(&mut self, family: String, point_id: String) {
        self.key_families
            .entry(family)
            .or_default()
            .insert(point_id);
    }

    fn record_registration_error(&mut self, message: impl Into<String>) {
        if self.registration_error.is_none() {
            self.registration_error = Some(message.into());
        }
    }

    /// Returns the first registration incompatibility, if any.
    #[doc(hidden)]
    #[must_use]
    pub fn registration_error(&self) -> Option<&str> {
        self.registration_error.as_deref()
    }

    /// Installs the transport that routes outbound typed calls.
    pub fn set_transport(&self, transport: SharedRpcTransport) {
        let _ = self.transport.set(transport);
    }

    /// Returns registered typed extensions for `point_id` in id order.
    pub fn extension_calls(
        &self,
        point_id: &str,
    ) -> impl Iterator<Item = (&str, &Box<dyn ErasedExtensionInstance>)> {
        self.typed_extensions
            .get(point_id)
            .into_iter()
            .flat_map(|calls| calls.iter().map(|(id, call)| (id.as_str(), call)))
    }

    /// Returns typed interface descriptors registered during load.
    #[must_use]
    pub fn typed_registrations(&self) -> Vec<TypedInterfaceDescriptor> {
        let mut families_by_point: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (family, members) in &self.key_families {
            for member in members {
                families_by_point
                    .entry(member.as_str())
                    .or_default()
                    .push(family.clone());
            }
        }
        self.typed_extensions
            .iter()
            .flat_map(|(point, calls)| {
                let families = families_by_point
                    .get(point.as_str())
                    .cloned()
                    .unwrap_or_default();
                calls
                    .iter()
                    .map(move |(implementation_id, call)| TypedInterfaceDescriptor {
                        point: point.clone(),
                        implementation_id: implementation_id.clone(),
                        hash: call.hash(),
                        abi_version: call.abi_version(),
                        families: families.clone(),
                    })
            })
            .collect()
    }

    pub(crate) fn find_typed(
        &self,
        implementation_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Option<&dyn ErasedExtensionInstance> {
        self.typed_extensions.values().find_map(|calls| {
            calls
                .get(implementation_id)
                .filter(|call| call.hash() == trait_hash && call.abi_version() == abi_version)
                .map(std::convert::AsRef::as_ref)
        })
    }

    fn find_local(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
    ) -> Option<&dyn ErasedExtensionInstance> {
        if let Some(call) = self.find_typed(&target.implementation_id, trait_hash, abi_version) {
            return Some(call);
        }
        self.typed_extensions
            .get(&target.implementation_id)
            .and_then(|calls| {
                calls
                    .values()
                    .find(|call| call.hash() == trait_hash && call.abi_version() == abi_version)
                    .map(std::convert::AsRef::as_ref)
            })
    }

    fn local_targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Vec<RemoteTarget> {
        if let Some(members) = self.key_families.get(point_id) {
            return members
                .iter()
                .flat_map(|member| self.typed_extensions.get(member).into_iter())
                .flat_map(|calls| calls.iter())
                .filter(|(_, call)| call.hash() == trait_hash && call.abi_version() == abi_version)
                .map(|(implementation_id, _)| RemoteTarget::new(implementation_id.clone(), 1))
                .collect();
        }
        self.typed_extensions
            .get(point_id)
            .into_iter()
            .flat_map(|calls| calls.iter())
            .filter(|(_, call)| call.hash() == trait_hash && call.abi_version() == abi_version)
            .map(|(implementation_id, _)| RemoteTarget::new(implementation_id.clone(), 1))
            .collect()
    }

    fn local_transport(&self, task_id: u64, generation: u64) -> Option<SharedRpcTransport> {
        let local = self.self_weak.get()?.clone();
        let calls = self.host_calls.get()?.clone();
        Some(Arc::new(LocalTransport {
            local,
            calls,
            task_id,
            generation,
        }))
    }

    /// Dispatches one queued runtime request to a local typed implementation.
    #[must_use]
    pub fn invoke(&self, request: &RuntimeRequest) -> RuntimeResponse {
        let Some(call) = self.find_local(&request.target, request.trait_hash, request.abi_version)
        else {
            return RuntimeResponse::Err(ExtensionError::new(format!(
                "no typed implementation `{}` for trait hash {:016x}",
                request.target.implementation_id, request.trait_hash
            )));
        };
        let context = match self.local_transport(0, request.target.generation) {
            Some(transport) => {
                RegistryContext::with_transport(transport, request.target.generation)
            }
            None => match self.transport.get().cloned() {
                Some(transport) => {
                    RegistryContext::with_transport(transport, request.target.generation)
                }
                None => RegistryContext::empty(request.target.generation),
            },
        };
        RuntimeResponse::from(call.process(&context, &request.payload))
    }

    /// Dispatches one queued request with a task context attached.
    ///
    /// Implementations whose methods call other points need a `ExtensionContext` in the
    /// context; this is the internal fast path used by a host root context.
    #[must_use]
    pub fn invoke_with_task(
        &self,
        request: &RuntimeRequest,
        cx: crate::ExtensionContext,
    ) -> RuntimeResponse {
        let Some(call) = self.find_local(&request.target, request.trait_hash, request.abi_version)
        else {
            return RuntimeResponse::Err(ExtensionError::new(format!(
                "no typed implementation `{}` for trait hash {:016x}",
                request.target.implementation_id, request.trait_hash
            )));
        };
        let cx = cx;
        let context = match self.local_transport(cx.task_id(), request.target.generation) {
            Some(transport) => crate::registry::RegistryContext::with_transport(
                transport,
                request.target.generation,
            )
            .with_task(cx),
            None => {
                crate::registry::RegistryContext::empty(request.target.generation).with_task(cx)
            }
        };
        RuntimeResponse::from(call.process(&context, &request.payload))
    }

    /// Installs the host call interface used by guest tasks.
    pub fn set_runtime_calls(&self, calls: Arc<dyn RuntimeCalls>) {
        let _ = self.host_calls.set(calls);
    }

    /// Starts one guest task.
    pub fn start_task(
        &self,
        task_id: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let call = self
            .find_local(&request.target, request.trait_hash, request.abi_version)
            .ok_or_else(|| {
                ExtensionError::new(format!(
                    "no typed implementation `{}` for trait hash {:016x}",
                    request.target.implementation_id, request.trait_hash
                ))
            })?;
        let context = match self.host_calls.get().cloned() {
            Some(calls) => {
                let cx = match self.self_weak.get().cloned() {
                    Some(local) => ExtensionContext::with_local(
                        task_id,
                        calls,
                        local,
                        request.target.generation,
                    ),
                    None => ExtensionContext::new(task_id, calls, request.target.generation),
                };
                RegistryContext::with_transport(cx.transport(), request.target.generation)
                    .with_task(cx)
            }
            None => RegistryContext::empty(request.target.generation),
        };
        let future = call.process_task(&context, &request.payload);
        let task = self.next_task.fetch_add(1, Ordering::Relaxed) + 1;
        self.tasks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(task, Box::pin(future));
        Ok(task)
    }

    /// Polls one guest task. The host re-polls only after a call completes.
    #[must_use]
    pub fn poll_task(&self, task: u64) -> TaskPoll {
        let mut tasks = self
            .tasks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(mut future) = tasks.remove(&task) else {
            return TaskPoll::Error(ExtensionError::new("guest task is missing"));
        };
        drop(tasks);
        let mut context = Context::from_waker(Waker::noop());
        let poll = future.as_mut().poll(&mut context);
        match poll {
            Poll::Ready(reply) => TaskPoll::from(reply),
            Poll::Pending => {
                self.tasks
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(task, future);
                TaskPoll::Pending
            }
        }
    }

    /// Releases one guest task.
    pub fn release_task(&self, task: u64) {
        let _ = self
            .tasks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&task);
    }

    /// Polls one guest task and returns serialized `TaskPoll` bytes.
    #[must_use]
    pub fn poll_task_result(&self, task: u64) -> Option<(*const u8, usize)> {
        let poll = self.poll_task(task);
        let bytes = crate::bitcode::serialize(&poll).ok()?;
        if bytes.len() > crate::abi::MAX_OUTPUT_BYTES {
            return None;
        }
        let mut buffer = self
            .last_task_bytes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *buffer = bytes;
        Some((buffer.as_ptr(), buffer.len()))
    }

    /// Polls one guest task and returns a packed native pointer.
    #[must_use]
    pub fn poll_task_pointer(&self, task: u64) -> i64 {
        self.poll_task_result(task)
            .map_or(0, |(ptr, len)| pack_native_ptr_len(ptr as usize, len))
    }

    /// Declares one extension point.
    pub fn register_point_descriptor(&mut self, descriptor: ExtensionPointDescriptor) {
        let existing = self.extension_points.get(&descriptor.id).cloned();
        if let Some(existing) = existing {
            if existing != descriptor {
                self.record_registration_error(format!(
                    "extension point {} was declared with a conflicting interface version",
                    descriptor.id
                ));
                return;
            }
        }
        self.extension_points
            .insert(descriptor.id.clone(), descriptor);
    }

    /// Records a point this pack contributes to with `add`.
    pub(crate) fn record_add(&mut self, id: String) {
        self.add_points.insert(id);
    }

    /// Records a point this pack replaces.
    pub(crate) fn record_replace(&mut self, id: String) {
        self.replace_points.insert(id);
    }

    pub(crate) fn record_required(&mut self, id: String) {
        self.required_points.insert(id);
    }

    /// Records a point this pack needs but does not define.
    pub(crate) fn record_dependency(&mut self, id: String) {
        self.dependencies.insert(id);
    }

    pub(crate) fn declared_adds(&self) -> Vec<String> {
        self.add_points.iter().cloned().collect()
    }

    pub(crate) fn declared_required(&self) -> Vec<String> {
        self.required_points.iter().cloned().collect()
    }

    pub(crate) fn declared_replaces(&self) -> Vec<String> {
        self.replace_points.iter().cloned().collect()
    }

    pub(crate) fn declared_dependencies(&self) -> Vec<String> {
        self.dependencies.iter().cloned().collect()
    }

    /// Stores an already-erased implementation under a generated id.
    pub(crate) fn register_erased(
        &mut self,
        point_id: String,
        instance: Box<dyn ErasedExtensionInstance>,
    ) {
        let index = self.next_implementation.fetch_add(1, Ordering::Relaxed) + 1;
        let id = format!("{point_id}#{index}");
        self.typed_extensions
            .entry(point_id)
            .or_default()
            .insert(id, instance);
    }

    /// Registers one real-time device instance under a stable type id.
    pub fn register_device(
        &mut self,
        type_id: impl Into<String>,
        device: Box<dyn crate::DeviceExtension>,
    ) {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(type_id.into(), Arc::new(Mutex::new(device)));
    }

    /// Returns the descriptors of all registered devices.
    #[must_use]
    pub fn device_descriptors(&self) -> Vec<crate::DeviceDescriptor> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|(type_id, device)| crate::DeviceDescriptor {
                type_id: type_id.clone(),
                descriptor: device
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .descriptor(),
            })
            .collect()
    }

    /// Returns one device instance by type id.
    #[must_use]
    pub fn device_instance(
        &self,
        type_id: &str,
    ) -> Option<Arc<Mutex<Box<dyn crate::DeviceExtension>>>> {
        self.devices
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(type_id)
            .cloned()
    }

    /// Returns the declared extension point ids in stable order.
    pub fn extension_points(&self) -> impl Iterator<Item = &str> {
        self.extension_points.keys().map(String::as_str)
    }

    /// Returns the bounded runtime registration manifest.
    #[must_use]
    pub fn registrations(&self) -> PackRegistrations {
        PackRegistrations {
            version: crate::registration::REGISTRATION_MANIFEST_VERSION,
            points: self.extension_points.values().cloned().collect(),
            states: self
                .states
                .keys()
                .map(|id| crate::registration::StateDescriptor { id: id.clone() })
                .collect(),
            typed_interfaces: self.typed_registrations(),
            replaces: self.declared_replaces(),
            requires: self.declared_required(),
            dependencies: self.declared_dependencies(),
        }
    }

    /// Serializes the registration manifest into the runtime result buffer.
    #[must_use]
    pub fn registrations_result(&self) -> Option<(usize, usize)> {
        let bytes = serde_json::to_vec(&self.registrations()).ok()?;
        if bytes.len() > crate::abi::MAX_OUTPUT_BYTES {
            return None;
        }
        let mut buffer = self.last_registration_bytes.lock().ok()?;
        *buffer = bytes;
        Some((buffer.as_ptr() as usize, buffer.len()))
    }

    /// Returns a packed pointer to the serialized registration manifest.
    #[must_use]
    pub fn registrations_pointer(&self) -> i64 {
        self.registrations_result()
            .map_or(0, |(ptr, len)| pack_native_ptr_len(ptr, len))
    }

    /// Dispatches a bitcode-encoded [`RuntimeRequest`] and stores the encoded
    /// [`RuntimeResponse`].
    #[must_use]
    pub fn invoke_result(&self, bytes: &[u8]) -> Option<(*const u8, usize)> {
        let request = bitcode::deserialize::<RuntimeRequest>(bytes).ok()?;
        let response = self.invoke(&request);
        let bytes = bitcode::serialize(&response).ok()?;
        if bytes.len() > crate::abi::MAX_OUTPUT_BYTES {
            return None;
        }
        let mut buffer = self.last_invoke_bytes.lock().ok()?;
        *buffer = bytes;
        Some((buffer.as_ptr(), buffer.len()))
    }

    /// Dispatches a packed runtime request and returns a packed response.
    #[must_use]
    pub fn invoke_pointer(&self, bytes: &[u8]) -> i64 {
        self.invoke_result(bytes)
            .map_or(0, |(ptr, len)| pack_native_ptr_len(ptr as usize, len))
    }
}

pub(crate) struct LocalTransport {
    local: Weak<Extension>,
    calls: Arc<dyn RuntimeCalls>,
    task_id: u64,
    generation: u64,
}

impl LocalTransport {
    pub(crate) fn new(
        local: Weak<Extension>,
        calls: Arc<dyn RuntimeCalls>,
        task_id: u64,
        generation: u64,
    ) -> Self {
        Self {
            local,
            calls,
            task_id,
            generation,
        }
    }

    fn remote(&self) -> SharedRpcTransport {
        crate::task::runtime_transport(Arc::clone(&self.calls), self.task_id)
    }

    fn nested(&self) -> SharedRpcTransport {
        Arc::new(Self {
            local: self.local.clone(),
            calls: Arc::clone(&self.calls),
            task_id: self.task_id,
            generation: self.generation,
        })
    }
}

impl RpcTransport for LocalTransport {
    fn invoke(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> Result<Vec<u8>, ExtensionError> {
        if let Some(extension) = self.local.upgrade()
            && let Some(instance) = extension.find_local(target, trait_hash, abi_version)
        {
            let context = RegistryContext::with_transport(self.nested(), self.generation);
            return instance.process(&context, payload);
        }
        self.remote()
            .invoke(target, trait_hash, abi_version, method, payload)
    }

    fn invoke_task(
        &self,
        target: &RemoteTarget,
        trait_hash: u64,
        abi_version: u32,
        method: &'static str,
        payload: &[u8],
    ) -> crate::Task<Result<Vec<u8>, ExtensionError>> {
        if let Some(extension) = self.local.upgrade()
            && let Some(instance) = extension.find_local(target, trait_hash, abi_version)
        {
            let cx = ExtensionContext::with_local(
                self.task_id,
                Arc::clone(&self.calls),
                self.local.clone(),
                self.generation,
            );
            let context =
                RegistryContext::with_transport(self.nested(), self.generation).with_task(cx);
            return instance.process_task(&context, payload);
        }
        self.remote()
            .invoke_task(target, trait_hash, abi_version, method, payload)
    }

    fn targets(
        &self,
        point_id: &str,
        trait_hash: u64,
        abi_version: u32,
    ) -> Result<Vec<RemoteTarget>, ExtensionError> {
        let mut targets = self.local.upgrade().map_or_else(Vec::new, |extension| {
            extension.local_targets(point_id, trait_hash, abi_version)
        });
        for target in self.remote().targets(point_id, trait_hash, abi_version)? {
            if !targets
                .iter()
                .any(|local| local.implementation_id == target.implementation_id)
            {
                targets.push(target);
            }
        }
        Ok(targets)
    }
}

fn pack_native_ptr_len(ptr: usize, len: usize) -> i64 {
    let Ok(ptr) = u32::try_from(ptr) else {
        return 0;
    };
    let Ok(len) = u32::try_from(len) else {
        return 0;
    };
    i64::try_from(pack_ptr_len(ptr, len)).unwrap_or(0)
}

impl Default for Extension {
    fn default() -> Self {
        Self::new()
    }
}

/// Serializes the registration manifest and stores it in the extension buffer.
#[must_use]
pub fn registrations_pointer(extension: &Extension) -> i64 {
    extension.registrations_pointer()
}

/// Returns a packed pointer for one borrowed byte slice.
#[must_use]
pub fn packed_bytes(bytes: &[u8]) -> i64 {
    packed_pointer(bytes)
}
