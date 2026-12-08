//! Real-time device interface.
//!
//! Devices deliberately do not use typed async RPC. The host calls `process`
//! with borrowed audio buffers while running an audio callback, so it must not
//! allocate or block.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::ExtensionError;

/// One registered, shared real-time device instance.
pub type SharedDevice = Arc<Mutex<Box<dyn DeviceExtension>>>;

/// All registered devices by stable type id.
pub type DeviceTable = BTreeMap<String, SharedDevice>;

/// One registered device, identified by a host-defined type id.
#[derive(Debug, Clone)]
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

    /// Processes one audio block.
    ///
    /// `inputs` and `outputs` are interleaved channel buffers. The method must
    /// not allocate, block, or call other extension points.
    fn process(
        &mut self,
        frames: u32,
        inputs: &[&[f32]],
        outputs: &mut [&mut [f32]],
        sample_position: u64,
    ) -> Result<(), ExtensionError>;
}
