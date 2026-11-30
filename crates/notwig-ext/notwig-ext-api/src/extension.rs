use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};

use notwig_core::ParamId;
use notwig_core::dsp::DeviceSpec;

use crate::abi::{
    AbiStatus, DeviceStore, pack_ptr_len, packed_pointer, with_audio_frames, with_audio_frames_ptr,
};
use crate::context::{DeviceDrawContext, DeviceMeterSnapshot};
use crate::extension_point::ExtensionPoint;
use crate::note::{NOTE_EVENT_BYTES, NoteEvent, decode_note_event};
use crate::registration::{
    DeviceRegistrationDescriptor, ExtensionPointDescriptor, ExtensionRegistrations,
    TypedInterfaceDescriptor,
};
use crate::registry::ExtensionContext;
use crate::rpc::{
    ErasedExtensionInstance, ExtensionError, ExtensionInstance, ExtensionTrait, RegistrationError,
    SharedRpcTransport,
};
use crate::runtime::{RuntimeRequest, RuntimeResponse};
use crate::task::{Cx, HostCalls, TaskPoll};

/// Built-in extension point for device implementations.
pub const EP_NOTWIG_DEVICES: ExtensionPoint<dyn DeviceExtension> =
    ExtensionPoint::new("notwig.devices");

/// A device implemented by a WASM extension.
///
/// The host calls [`spec`](Self::spec) once during registration. Each device
/// instance is created with [`new`](Self::new), then receives prepare,
/// parameter, process, and panel draw calls through the ABI.
///
/// Implement [`draw`](Self::draw) with the guest egui API and the
/// shared components in `notwig_ui`. The extension runtime owns the private
/// egui context, so implementations only need to keep their own view state on
/// the device.
pub trait DeviceExtension: Send + 'static {
    /// Creates a device instance.
    fn new() -> Self
    where
        Self: Sized;

    /// Describes the device and its parameters.
    fn spec() -> DeviceSpec
    where
        Self: Sized;

    /// Draws the device panel with the real egui API inside the guest.
    ///
    /// `meter` carries the latest engine-measured input/output peaks.
    /// Parameter changes must go through
    /// [`crate::panel_frame::set_param_normalized`] or
    /// [`crate::panel_frame::set_param_value`].
    ///
    /// # Borrow lifetime
    ///
    /// `ui` and its underlying egui context are owned by the extension runtime
    /// and are only valid for the duration of this call. Do not store `ui` or
    /// any reference derived from it; copy out the values you need into device
    /// state. Panels run on the UI/display path, not the audio path.
    fn draw(&mut self, ui: &mut egui::Ui, meter: DeviceMeterSnapshot);

    /// Prepares the processor for a sample rate and channel count.
    fn prepare(&mut self, _sample_rate: u32, _channels: u16) {}

    /// Applies a parameter value from the host.
    ///
    /// Returns `true` when the parameter was recognized.
    fn set_param(&mut self, _param_id: ParamId, _value: f64) -> bool {
        false
    }

    /// Handles one note event before [`process`](Self::process) runs.
    ///
    /// Events are delivered in block order and `sample_offset` is relative to
    /// the start of the upcoming block. Effect devices can ignore this hook.
    fn note_event(&mut self, _event: NoteEvent) {}

    /// Processes interleaved `f32` samples in place.
    ///
    /// # Real-time
    ///
    /// This method runs on the audio path and must not allocate, block, perform
    /// I/O, load plugins, or run unbounded work. All setup belongs in
    /// [`new`](Self::new) or [`prepare`](Self::prepare), and any runtime problem
    /// should be surfaced through the returned status rather than by unwinding
    /// across the ABI.
    fn process(&mut self, samples: &mut [f32]);

    /// Returns the reported processing latency in samples.
    fn latency(&self) -> u32 {
        0
    }
}

trait DeviceInstance: Send {
    fn draw(&mut self, ui: &mut egui::Ui, meter: DeviceMeterSnapshot);
    fn prepare(&mut self, sample_rate: u32, channels: u16);
    fn set_param(&mut self, param_id: ParamId, value: f64) -> bool;
    fn note_event(&mut self, event: NoteEvent);
    fn process(&mut self, samples: &mut [f32]);
    fn latency(&self) -> u32;
}

impl<T: DeviceExtension> DeviceInstance for T {
    fn draw(&mut self, ui: &mut egui::Ui, meter: DeviceMeterSnapshot) {
        DeviceExtension::draw(self, ui, meter);
    }

    fn prepare(&mut self, sample_rate: u32, channels: u16) {
        DeviceExtension::prepare(self, sample_rate, channels);
    }

    fn set_param(&mut self, param_id: ParamId, value: f64) -> bool {
        DeviceExtension::set_param(self, param_id, value)
    }

    fn note_event(&mut self, event: NoteEvent) {
        DeviceExtension::note_event(self, event);
    }

    fn process(&mut self, samples: &mut [f32]) {
        DeviceExtension::process(self, samples);
    }

    fn latency(&self) -> u32 {
        DeviceExtension::latency(self)
    }
}

struct RegisteredDevice {
    point: String,
    spec_json: Vec<u8>,
    create: fn() -> Box<dyn DeviceInstance>,
}

struct DeviceSlot {
    channels: usize,
    instance: Box<dyn DeviceInstance>,
    panel_context: Option<egui::Context>,
    last_panel_bytes: Vec<u8>,
}

fn create_instance<D: DeviceExtension>() -> Box<dyn DeviceInstance> {
    Box::new(D::new())
}

/// Extension runtime shared by the generated ABI exports.
pub struct Extension {
    extension_points: BTreeMap<String, ExtensionPointDescriptor>,
    typed_extensions: BTreeMap<String, BTreeMap<String, Box<dyn ErasedExtensionInstance>>>,
    registration_error: Option<String>,
    transport: OnceLock<SharedRpcTransport>,
    devices: BTreeMap<String, RegisteredDevice>,
    last_registration_bytes: Mutex<Vec<u8>>,
    last_invoke_bytes: Mutex<Vec<u8>>,
    instances: DeviceStore<DeviceSlot>,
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
            devices: BTreeMap::new(),
            last_registration_bytes: Mutex::new(Vec::new()),
            last_invoke_bytes: Mutex::new(Vec::new()),
            instances: DeviceStore::new(),
            host_calls: OnceLock::new(),
            tasks: Mutex::new(BTreeMap::new()),
            last_task_bytes: Mutex::new(Vec::new()),
            next_task: AtomicU64::new(0),
        }
    }

    /// Registers one typed implementation on `point`.
    ///
    /// The trait id compiled into `T` must match the trait id recorded for the
    /// point during preload. A mismatch marks the extension load as failed
    /// instead of accepting an incompatible implementation.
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

    /// Registers a device extension implementation.
    ///
    /// The type selects the implementation; the runtime constructs device
    /// instances with [`DeviceExtension::new`]. DSP stays on the dedicated ABI.
    pub fn register_device_extension<D: DeviceExtension>(&mut self, instance: D) {
        drop(instance);
        self.register_device_at::<D>(EP_NOTWIG_DEVICES.id());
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
    ///
    /// Only the first transport is retained; the runtime owns it for the
    /// lifetime of the loaded extension.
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
    ///
    /// The runtime calls this reentrantly when pumping its queue, so the
    /// implementation must tolerate a nested call while an outbound request is
    /// waiting.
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
    ///
    /// Only the first interface is retained.
    pub fn set_host_calls(&self, calls: Arc<dyn HostCalls>) {
        let _ = self.host_calls.set(calls);
    }

    /// Starts one guest task.
    ///
    /// The guest stores the future; the host polls it with [`poll_task`](Self::poll_task)
    /// and releases it with [`release_task`](Self::release_task).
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
    ///
    /// The buffer stays valid until the next poll on this extension.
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
    ///
    /// Point declarations belong to the preload phase, before contributors can
    /// register implementations.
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

    fn register_device_at<D: DeviceExtension>(&mut self, point: &str) {
        let spec = D::spec();
        let type_id = spec.type_id.clone();
        let spec_json = serde_json::to_vec(&spec).unwrap_or_default();
        self.devices.insert(
            type_id,
            RegisteredDevice {
                point: point.to_owned(),
                spec_json,
                create: create_instance::<D>,
            },
        );
    }

    /// Returns the bounded runtime registration manifest.
    #[must_use]
    pub fn registrations(&self) -> ExtensionRegistrations {
        ExtensionRegistrations {
            version: crate::registration::REGISTRATION_MANIFEST_VERSION,
            points: self.extension_points.values().cloned().collect(),
            devices: self
                .devices
                .iter()
                .map(|(type_id, device)| DeviceRegistrationDescriptor {
                    point: device.point.clone(),
                    type_id: type_id.clone(),
                })
                .collect(),
            commands: Vec::new(),
            audio_sub_editors: Vec::new(),
            bottom_panels: Vec::new(),
            typed_interfaces: self.typed_registrations(),
        }
    }

    /// Serializes the registration manifest into the runtime result buffer.
    ///
    /// Returns `None` when serialization fails.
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
    ///
    /// Returns a pointer/length pair into extension-owned memory, or `None` for
    /// malformed input or an oversized response.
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

    /// Returns a packed pointer to the serialized spec for `type_id`.
    ///
    /// Returns `0` when the type is unknown or the pointer/length does not fit
    /// the packed 32-bit fields. The pointed-to bytes stay valid until that
    /// device type is registered again or the [`Extension`] is dropped; the host
    /// copies the spec immediately after this call.
    #[must_use]
    pub fn describe_pointer(&self, type_id: &str) -> i64 {
        self.describe_bytes(type_id).map_or(0, packed_pointer)
    }

    /// Returns the serialized spec bytes for `type_id`.
    ///
    /// The returned slice borrows this runtime and is valid until the same type
    /// is registered again or the extension is dropped. Returns `None` for an
    /// unknown type.
    #[must_use]
    pub fn describe_bytes(&self, type_id: &str) -> Option<&[u8]> {
        self.devices
            .get(type_id)
            .map(|device| device.spec_json.as_slice())
    }

    /// Creates a device instance and returns its nonzero handle, or `-1` when
    /// `type_id` is unknown.
    ///
    /// This locks and allocates and must not be called from the audio callback.
    pub fn create_device(&self, type_id: &str) -> i32 {
        let Some(device) = self.devices.get(type_id) else {
            return -1;
        };
        let instance = (device.create)();
        self.instances.create(DeviceSlot {
            channels: 2,
            instance,
            panel_context: None,
            last_panel_bytes: Vec::new(),
        })
    }

    /// Destroys a device instance.
    pub fn destroy_device(&self, handle: i32) {
        let _ = self.instances.remove(handle);
    }

    /// Prepares a device instance.
    pub fn prepare(&self, handle: i32, sample_rate: u32, channels: u16) -> Result<(), AbiStatus> {
        self.instances.with(handle, |slot| {
            slot.channels = usize::from(channels.max(1));
            slot.instance.prepare(sample_rate, channels);
        })
    }

    /// Applies a parameter value to a device instance.
    pub fn set_param(&self, handle: i32, param_id: ParamId, value: f64) -> Result<bool, AbiStatus> {
        self.instances
            .with(handle, |slot| slot.instance.set_param(param_id, value))
    }

    /// Processes one block of interleaved audio after delivering note events.
    ///
    /// `audio_ptr` is a guest linear-memory offset to `frames * channels`
    /// interleaved samples. `events` is a sequence of fixed-size
    /// [`NOTE_EVENT_BYTES`] records. Returns [`AbiStatus::UnknownDevice`] for a
    /// missing handle or [`AbiStatus::InvalidArgument`] for an invalid buffer.
    ///
    /// # Real-time
    ///
    /// This is on the audio path and performs no allocation or I/O of its own
    /// beyond the guest device implementation, which must also obey the
    /// real-time rules of [`DeviceExtension::process`].
    pub fn process(
        &self,
        handle: i32,
        audio_ptr: i32,
        frames: usize,
        events: &[u8],
    ) -> Result<(), AbiStatus> {
        let processed = self.instances.with(handle, |slot| {
            deliver_events(slot, events);
            let channels = slot.channels.max(1);
            with_audio_frames(audio_ptr, frames, channels, |samples| {
                slot.instance.process(samples);
            })
        })?;
        processed.ok_or(AbiStatus::InvalidArgument)
    }

    /// Processes one block from a native host pointer.
    ///
    /// The native shared-library ABI passes ordinary process pointers, so the
    /// host can process its audio buffer in place without copying.
    ///
    /// # Safety
    ///
    /// `audio_ptr` must be valid for exclusive access to `frames * channels`
    /// `f32` samples, 4-byte aligned, and non-aliasing for the duration of the
    /// call. See [`crate::abi::with_audio_frames_ptr`].
    ///
    /// # Real-time
    ///
    /// Runs on the audio path and follows the same no-allocate, no-block,
    /// no-I/O rule as [`process`](Self::process).
    #[allow(unsafe_code)]
    pub unsafe fn process_ptr(
        &self,
        handle: i32,
        audio_ptr: *mut f32,
        frames: usize,
        events: &[u8],
    ) -> Result<(), AbiStatus> {
        let processed = self.instances.with(handle, |slot| {
            deliver_events(slot, events);
            let channels = slot.channels.max(1);
            unsafe {
                with_audio_frames_ptr(audio_ptr, frames, channels, |samples| {
                    slot.instance.process(samples);
                })
            }
        })?;
        processed.ok_or(AbiStatus::InvalidArgument)
    }

    /// Returns the reported device latency.
    #[must_use]
    pub fn latency(&self, handle: i32) -> u32 {
        self.instances
            .with(handle, |slot| slot.instance.latency())
            .unwrap_or(0)
    }

    /// Draws a device panel and returns a packed pointer to the serialized
    /// [`crate::panel_frame::PanelFrame`].
    #[must_use]
    pub fn draw_pointer(&self, handle: i32, context_bytes: &[u8]) -> i64 {
        let Some((ptr, len)) = self.draw_bytes(handle, context_bytes) else {
            return 0;
        };
        pack_native_ptr_len(ptr as usize, len)
    }

    /// Draws a device panel and returns a pointer/length pair to the serialized
    /// [`crate::panel_frame::PanelFrame`].
    ///
    /// The pointer stays valid until the next draw on the same handle, after
    /// which the backing bytes may be replaced. The host must copy or consume
    /// the frame before drawing that handle again. Returns `None` for an
    /// unknown handle, an invalid context or input snapshot, or a frame that
    /// fails validation.
    #[must_use]
    pub fn draw_bytes(&self, handle: i32, context_bytes: &[u8]) -> Option<(*const u8, usize)> {
        let context = postcard::from_bytes::<DeviceDrawContext>(context_bytes).ok()?;
        context.input.validate().ok()?;
        let DeviceDrawContext {
            input,
            theme,
            meter,
            ..
        } = context;
        self.instances
            .with(handle, move |slot| {
                let DeviceSlot {
                    instance,
                    panel_context,
                    last_panel_bytes,
                    ..
                } = slot;
                let context = panel_context.get_or_insert_with(egui::Context::default);
                let frame = crate::panel_frame::run_frame(context, input, &theme, |ui| {
                    instance.draw(ui, meter);
                });
                if frame.validate().is_err() {
                    return None;
                }
                *last_panel_bytes = postcard::to_allocvec(&frame).ok()?;
                Some((last_panel_bytes.as_ptr(), last_panel_bytes.len()))
            })
            .ok()
            .flatten()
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

fn deliver_events(slot: &mut DeviceSlot, events: &[u8]) {
    for bytes in events.chunks_exact(NOTE_EVENT_BYTES) {
        if let Some(event) = decode_note_event(bytes) {
            slot.instance.note_event(event);
        }
    }
}

impl Default for Extension {
    fn default() -> Self {
        Self::new()
    }
}
