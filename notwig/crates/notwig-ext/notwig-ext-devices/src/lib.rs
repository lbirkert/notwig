//! Stock extension devices bundled with Notwig.
//!
//! Device implementations live in `devices`. This crate root only wires the
//! public surface and keeps the lifecycle entrypoints last.

mod devices;

pub use devices::*;
pub(crate) use devices::{dynamics, synth, ui, util};

use notwig_contracts::{DeviceExtension, ExtensionBuilder, UnloadContext, notwig_ext};

#[notwig_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension.register_device_extension(devices::CompressorDevice::new());
    extension.register_device_extension(devices::ClipperDevice::new());
    extension.register_device_extension(devices::DelayDevice::new());
    extension.register_device_extension(devices::ChorusDevice::new());
    extension.register_device_extension(devices::TransientDevice::new());
    extension.register_device_extension(devices::LimiterDevice::new());
    extension.register_device_extension(devices::GateDevice::new());
    extension.register_device_extension(devices::ReverbDevice::new());
    extension.register_device_extension(devices::SynthDevice::new());
    extension.register_device_extension(devices::GainDevice::new());
}

#[notwig_ext(unload)]
pub fn unload(_context: &mut UnloadContext) {}
