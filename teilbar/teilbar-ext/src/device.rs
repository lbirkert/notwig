//! Real-time device interface and device registry.
//!
//! Devices use the dedicated real-time `process` interface rather than the
//! general extension trait catalog. The host calls `process` with borrowed audio
//! buffers while running an audio callback, so it must not allocate or block.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::ExtensionError;

/// Host-visible descriptor for one registered device type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDescriptor {
    pub type_id: String,
    pub descriptor: Vec<u8>,
}

/// One audio-ready extension instance.
pub trait DeviceExtension: Send + Sync {
    /// Bitcode-encoded, host-defined descriptor for this device.
    fn descriptor(&self) -> Vec<u8>;

    /// Prepares the device for a sample rate and maximum block size.
    fn prepare(&mut self, sample_rate: u32, block_size: u32) -> Result<(), ExtensionError>;

    /// Reports the device's latency in samples.
    fn latency(&self) -> u32;

    /// Sets one parameter by host-defined id.
    fn set_param(&mut self, id: u64, value: f32) -> Result<(), ExtensionError>;

    /// Processes one interleaved audio block in place.
    ///
    /// The method must not allocate, block, or call other extension points.
    fn process(
        &mut self,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), ExtensionError>;
}

/// One registered, shared real-time device instance.
pub type SharedDevice = Arc<Mutex<Box<dyn DeviceExtension>>>;

/// All registered devices by stable type id.
pub type DeviceTable = BTreeMap<String, SharedDevice>;

/// Stable handle for one created device instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceHandle(u32);

impl DeviceHandle {
    /// Creates a handle from its raw ABI value. Zero is not a valid handle.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Option<Self> {
        if raw == 0 { None } else { Some(Self(raw)) }
    }

    /// Returns the raw handle.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A factory that creates one independent device instance.
pub type DeviceFactory = Arc<dyn Fn() -> Box<dyn DeviceExtension> + Send + Sync>;

struct RegisteredDevice {
    descriptor: Vec<u8>,
    factory: DeviceFactory,
}

struct DeviceRegistry {
    types: BTreeMap<String, RegisteredDevice>,
    instances: BTreeMap<u32, SharedDevice>,
    next_handle: u32,
}

fn registry() -> &'static Mutex<DeviceRegistry> {
    static REGISTRY: OnceLock<Mutex<DeviceRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        Mutex::new(DeviceRegistry {
            types: BTreeMap::new(),
            instances: BTreeMap::new(),
            next_handle: 1,
        })
    })
}

/// Registers one device type with its descriptor and factory.
pub fn register_device(type_id: impl Into<String>, descriptor: Vec<u8>, factory: DeviceFactory) {
    registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .types
        .insert(
            type_id.into(),
            RegisteredDevice {
                descriptor,
                factory,
            },
        );
}

/// Returns the descriptor bytes of one registered device type.
#[must_use]
pub fn device_descriptor(type_id: &str) -> Option<Vec<u8>> {
    registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .types
        .get(type_id)
        .map(|registered| registered.descriptor.clone())
}

/// Lists all registered device type ids.
#[must_use]
pub fn device_types() -> Vec<String> {
    registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .types
        .keys()
        .cloned()
        .collect()
}

/// Creates one device instance and returns its handle.
#[must_use]
pub fn create_device(type_id: &str) -> Option<DeviceHandle> {
    let mut registry = registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let instance = {
        let registered = registry.types.get(type_id)?;
        Arc::new(Mutex::new((registered.factory)()))
    };
    let handle = registry.next_handle;
    registry.next_handle = registry.next_handle.wrapping_add(1);
    registry.instances.insert(handle, instance);
    Some(DeviceHandle(handle))
}

/// Drops one device instance.
pub fn destroy_device(handle: DeviceHandle) {
    registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .instances
        .remove(&handle.get());
}

/// Returns one created device instance.
#[must_use]
pub fn device(handle: DeviceHandle) -> Option<SharedDevice> {
    registry()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .instances
        .get(&handle.get())
        .cloned()
}

/// Runs `f` with one created device instance.
pub fn with_device<R>(
    handle: DeviceHandle,
    f: impl FnOnce(&mut dyn DeviceExtension) -> R,
) -> Option<R> {
    let shared = device(handle)?;
    let mut instance = shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Some(f(instance.as_mut()))
}
