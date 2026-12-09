//! Stock extension devices bundled with Notwig.
//!
//! Device implementations live in `devices`. This crate root only wires the
//! public surface and keeps the lifecycle entrypoints last.

mod devices;

pub use devices::*;
pub(crate) use devices::{dynamics, synth, ui, util};

use notwig_contracts::teilbar_ext::{ExtensionPack, teilbar_ext_pack};
use notwig_contracts::{
    DeviceExtension as LegacyDevice, LegacyDeviceAdapter, PACK, device::encode_device_spec,
};

fn add_device<D: LegacyDevice + 'static>(pack: &mut ExtensionPack) {
    let spec = D::spec();
    pack.adds_device(spec.type_id.clone(), encode_device_spec(&spec), || {
        Box::new(LegacyDeviceAdapter::new(D::new()))
    });
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    add_device::<devices::CompressorDevice>(pack);
    add_device::<devices::ClipperDevice>(pack);
    add_device::<devices::DelayDevice>(pack);
    add_device::<devices::ChorusDevice>(pack);
    add_device::<devices::TransientDevice>(pack);
    add_device::<devices::LimiterDevice>(pack);
    add_device::<devices::GateDevice>(pack);
    add_device::<devices::ReverbDevice>(pack);
    add_device::<devices::SynthDevice>(pack);
    add_device::<devices::GainDevice>(pack);
}
