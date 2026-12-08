//! Host-facing adapters for devices implemented by loaded extensions.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use teilbar_ext::{DeviceDescriptor, DeviceExtension, ExtensionError, SharedDevice};

use crate::abi::{ExtensionInstance, NativeInstance};

fn convert<T>(result: Result<T, crate::error::ExtensionError>) -> Result<T, ExtensionError> {
    result.map_err(|error| ExtensionError::new(error.to_string()))
}

/// One extension backend used only by device calls.
pub(crate) enum DeviceBinding {
    Wasm(ExtensionInstance),
    Native(NativeInstance),
}

impl DeviceBinding {
    fn types(&mut self) -> Result<Vec<String>, ExtensionError> {
        match self {
            Self::Wasm(instance) => convert(instance.device_types()),
            Self::Native(instance) => convert(instance.device_types()),
        }
    }

    fn descriptor(&mut self, type_id: &str) -> Result<Vec<u8>, ExtensionError> {
        match self {
            Self::Wasm(instance) => convert(instance.device_descriptor(type_id)),
            Self::Native(instance) => convert(instance.device_descriptor(type_id)),
        }
    }

    fn create(&mut self, type_id: &str) -> Result<u32, ExtensionError> {
        match self {
            Self::Wasm(instance) => convert(instance.device_create(type_id)),
            Self::Native(instance) => convert(instance.device_create(type_id)),
        }
    }

    fn destroy(&mut self, handle: u32) {
        match self {
            Self::Wasm(instance) => instance.device_destroy(handle),
            Self::Native(instance) => instance.device_destroy(handle),
        }
    }
}

/// All devices contributed by one loaded extension.
pub(crate) struct DeviceSet {
    pub(crate) descriptors: Vec<DeviceDescriptor>,
    pub(crate) instances: BTreeMap<String, SharedDevice>,
}

impl DeviceSet {
    pub(crate) fn empty() -> Self {
        Self {
            descriptors: Vec::new(),
            instances: BTreeMap::new(),
        }
    }
}

/// Builds the device set for one extension binding.
pub(crate) fn collect_devices(binding: DeviceBinding) -> Result<DeviceSet, ExtensionError> {
    let binding = Mutex::new(binding);
    let types = binding
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .types()?;
    let mut set = DeviceSet::empty();
    if types.is_empty() {
        return Ok(set);
    }
    let shared = Arc::new(binding);
    for type_id in types {
        let descriptor = shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .descriptor(&type_id)?;
        let handle = shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .create(&type_id)?;
        let device = GuestDevice {
            binding: Arc::clone(&shared),
            handle,
            type_id: type_id.clone(),
            descriptor: descriptor.clone(),
        };
        set.descriptors.push(DeviceDescriptor {
            type_id,
            descriptor,
        });
        set.instances.insert(
            device.type_id.clone(),
            Arc::new(Mutex::new(Box::new(device))),
        );
    }
    Ok(set)
}

struct GuestDevice {
    binding: Arc<Mutex<DeviceBinding>>,
    handle: u32,
    type_id: String,
    descriptor: Vec<u8>,
}

impl Drop for GuestDevice {
    fn drop(&mut self) {
        self.binding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .destroy(self.handle);
    }
}

impl DeviceExtension for GuestDevice {
    fn descriptor(&self) -> Vec<u8> {
        self.descriptor.clone()
    }

    fn prepare(&mut self, sample_rate: u32, block_size: u32) -> Result<(), ExtensionError> {
        let mut binding = self
            .binding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match &mut *binding {
            DeviceBinding::Wasm(instance) => {
                convert(instance.device_prepare(self.handle, sample_rate, block_size))
            }
            DeviceBinding::Native(instance) => {
                convert(instance.device_prepare(self.handle, sample_rate, block_size))
            }
        }
    }

    fn latency(&self) -> u32 {
        let mut binding = self
            .binding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match &mut *binding {
            DeviceBinding::Wasm(instance) => convert(instance.device_latency(self.handle)),
            DeviceBinding::Native(instance) => convert(instance.device_latency(self.handle)),
        }
        .unwrap_or(0)
    }

    fn set_param(&mut self, id: u64, value: f32) -> Result<(), ExtensionError> {
        let mut binding = self
            .binding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match &mut *binding {
            DeviceBinding::Wasm(instance) => {
                convert(instance.device_set_param(self.handle, id, value))
            }
            DeviceBinding::Native(instance) => {
                convert(instance.device_set_param(self.handle, id, value))
            }
        }
    }

    fn process(
        &mut self,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        sample_position: u64,
    ) -> Result<(), ExtensionError> {
        let mut binding = self
            .binding
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match &mut *binding {
            DeviceBinding::Wasm(instance) => convert(instance.device_process(
                self.handle,
                frames,
                channels,
                samples,
                events,
                sample_position,
            )),
            DeviceBinding::Native(instance) => convert(instance.device_process(
                self.handle,
                frames,
                channels,
                samples,
                events,
                sample_position,
            )),
        }
    }
}
