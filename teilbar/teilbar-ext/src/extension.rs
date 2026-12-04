use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};

use crate::abi::{pack_ptr_len, packed_pointer};
use crate::extension_point::ExtensionPoint;
use crate::registration::{
    ExtensionPointDescriptor, ExtensionRegistrations, TypedInterfaceDescriptor,
};
use crate::registry::ExtensionContext;
use crate::rpc::{
    ErasedExtensionInstance, ExtensionError, ExtensionInstance, ExtensionTrait, RegistrationError,
    SharedRpcTransport,
};
use crate::runtime::{RuntimeRequest, RuntimeResponse};
use crate::task::{Cx, HostCalls, TaskPoll};

/// Extension runtime shared by the generated ABI exports.
pub struct Extension {
    extension_points: BTreeMap<String, ExtensionPointDescriptor>,
    typed_extensions: BTreeMap<String, BTreeMap<String, Box<dyn ErasedExtensionInstance>>>,
    registration_error: Option<String>,
    transport: OnceLock<SharedRpcTransport>,
    last_registration_bytes: Mutex<Vec<u8>>,
    last_invoke_bytes: Mutex<Vec<u8>>,
    host_calls: OnceLock<Arc<dyn HostCalls>>,
    tasks: Mutex<BTreeMap<u64, GuestTask>>,
    last_task_bytes: Mutex<Vec<u8>>,
    next_task: AtomicU64,
}

type TaskReply = Result<Vec<u8>, ExtensionError>;
type GuestTask = Pin<Box<dyn Future<Output = TaskReply> + Send + 'static>>;

impl Extension {
    /// Creates an empty extension runtime.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            extension_points: BTreeMap::new(),
            typed_extensions: BTreeMap::new(),
            registration_error: None,
            transport: OnceLock::new(),
            last_registration_bytes: Mutex::new(Vec::new()),
            last_invoke_bytes: Mutex::new(Vec::new()),
            host_calls: OnceLock::new(),
            tasks: Mutex::new(BTreeMap::new()),
            last_task_bytes: Mutex::new(Vec::new()),
            next_task: AtomicU64::new(0),
        }
    }

    /// Registers one typed implementation on `point`.
    pub fn register_extension<T, I>(
        &mut self,
        point: ExtensionPoint<T>,
        instance: I,
    ) -> Result<(), RegistrationError>
    where
        T: ExtensionTrait + ?Sized + 'static,
        I: ExtensionInstance<T> + 'static,
    {
        let implementation_id = std::any::type_name::<I>().to_owned();
        self.typed_extensions
            .entry(point.id().to_owned())
            .or_default()
            .insert(implementation_id, instance.into_erased());
        Ok(())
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
        self.typed_extensions
            .iter()
            .flat_map(|(point, calls)| {
                calls
                    .iter()
                    .map(move |(implementation_id, call)| TypedInterfaceDescriptor {
                        point: point.clone(),
                        implementation_id: implementation_id.clone(),
                        hash: call.hash(),
                        abi_version: call.abi_version(),
                    })
            })
            .collect()
    }

    fn find_typed(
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

    /// Dispatches one queued runtime request to a local typed implementation.
    #[must_use]
    pub fn invoke(&self, request: &RuntimeRequest) -> RuntimeResponse {
        let Some(call) = self.find_typed(
            &request.target.implementation_id,
            request.trait_hash,
            request.abi_version,
        ) else {
            return RuntimeResponse::Err(ExtensionError::new(format!(
                "no typed implementation `{}` for trait hash {:016x}",
                request.target.implementation_id, request.trait_hash
            )));
        };
        let context = match self.transport.get().cloned() {
            Some(transport) => {
                ExtensionContext::with_transport(transport, request.target.generation)
            }
            None => ExtensionContext::empty(request.target.generation),
        };
        RuntimeResponse::from(call.process(&context, &request.method, &request.payload))
    }

    /// Installs the host call interface used by guest tasks.
    pub fn set_host_calls(&self, calls: Arc<dyn HostCalls>) {
        let _ = self.host_calls.set(calls);
    }

    /// Starts one guest task.
    pub fn start_task(
        &self,
        host_task: u64,
        request: &RuntimeRequest,
    ) -> Result<u64, ExtensionError> {
        let call = self
            .find_typed(
                &request.target.implementation_id,
                request.trait_hash,
                request.abi_version,
            )
            .ok_or_else(|| {
                ExtensionError::new(format!(
                    "no typed implementation `{}` for trait hash {:016x}",
                    request.target.implementation_id, request.trait_hash
                ))
            })?;
        let context =
            match self.host_calls.get().cloned() {
                Some(calls) => ExtensionContext::empty(request.target.generation)
                    .with_task(Cx::new(host_task, calls, request.target.generation)),
                None => ExtensionContext::empty(request.target.generation),
            };
        let future = call.process_task(&context, &request.method, &request.payload);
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
    pub fn register_extension_point<T: ?Sized>(&mut self, point: ExtensionPoint<T>) {
        let descriptor = ExtensionPointDescriptor {
            id: point.id().to_owned(),
            hash: point.hash(),
            abi_version: point.abi_version(),
        };
        let existing = self.extension_points.get(point.id()).cloned();
        if let Some(existing) = existing {
            if existing != descriptor {
                self.record_registration_error(format!(
                    "extension point {} was declared with a conflicting interface version",
                    point.id()
                ));
                return;
            }
        }
        self.extension_points
            .insert(descriptor.id.clone(), descriptor);
    }

    /// Returns the declared extension point ids in stable order.
    pub fn extension_points(&self) -> impl Iterator<Item = &str> {
        self.extension_points.keys().map(String::as_str)
    }

    /// Returns the bounded runtime registration manifest.
    #[must_use]
    pub fn registrations(&self) -> ExtensionRegistrations {
        ExtensionRegistrations {
            version: crate::registration::REGISTRATION_MANIFEST_VERSION,
            points: self.extension_points.values().cloned().collect(),
            typed_interfaces: self.typed_registrations(),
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
