//! Wire helpers for Notwig devices on the Teilbar real-time ABI.

use notwig_core::ParamId;
use notwig_core::dsp::DeviceSpec;
use notwig_core::dsp::devices::NoteEvent;

/// Stable prefix for the host-defined device descriptor bytes.
pub const DEVICE_DESCRIPTOR_VERSION: u32 = 1;

/// Encodes a device spec into the descriptor bytes used by the device ABI.
#[must_use]
pub fn encode_device_spec(spec: &DeviceSpec) -> Vec<u8> {
    let payload = (DEVICE_DESCRIPTOR_VERSION, spec);
    bitcode::serialize(&payload).unwrap_or_default()
}

/// Decodes descriptor bytes produced by [`encode_device_spec`].
pub fn decode_device_spec(bytes: &[u8]) -> Option<DeviceSpec> {
    let (version, spec): (u32, DeviceSpec) = bitcode::deserialize(bytes).ok()?;
    (version == DEVICE_DESCRIPTOR_VERSION).then_some(spec)
}

/// Maps a Notwig parameter id onto the stable numeric id used by the ABI.
#[must_use]
pub fn param_id_for(id: ParamId) -> u64 {
    let bytes = id.as_uuid().as_bytes();
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
}

/// Appends note events in the 12-byte real-time ABI format.
///
/// The output vector's capacity is retained between blocks so this does not
/// allocate on the audio thread after preparation.
pub fn encode_note_events(events: &[NoteEvent], out: &mut Vec<u8>) {
    out.clear();
    for event in events {
        out.extend_from_slice(&event.sample_offset.to_le_bytes());
        out.push(match event.kind {
            notwig_core::dsp::devices::NoteKind::Off => 0,
            notwig_core::dsp::devices::NoteKind::On => 1,
        });
        out.push(event.pitch);
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(&event.velocity.to_le_bytes());
    }
}
