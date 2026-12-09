//! Native device extension contract.

use notwig_core::dsp::DeviceSpec;

use crate::extension_point::ExtensionPoint;
use crate::note::NoteEvent;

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
    /// Parameter changes must go through the shared panel-frame setters
    /// (`set_param_normalized` / `set_param_value`).
    ///
    /// # Borrow lifetime
    ///
    /// `ui` and its underlying egui context are owned by the extension runtime
    /// and are only valid for the duration of this call. Do not store `ui` or
    /// any reference derived from it; copy out the values you need into device
    /// state. Panels run on the UI/display path, not the audio path.
    fn draw(&mut self, ui: &mut egui::Ui, meter: notwig_core::DeviceMeterSnapshot);

    /// Prepares the processor for a sample rate and channel count.
    fn prepare(&mut self, _sample_rate: u32, _channels: u16) {}

    /// Applies a parameter value from the host.
    ///
    /// Returns `true` when the parameter was recognized.
    fn set_param(&mut self, _param_id: notwig_core::ParamId, _value: f64) -> bool {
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


/// Stable prefix for the host-defined device descriptor bytes.
pub const DEVICE_DESCRIPTOR_VERSION: u32 = 1;

/// Encodes a device spec into the descriptor bytes used by the device ABI.
#[must_use]
pub fn encode_device_spec(spec: &notwig_core::dsp::DeviceSpec) -> Vec<u8> {
    let payload = (DEVICE_DESCRIPTOR_VERSION, spec);
    bitcode::serialize(&payload).unwrap_or_default()
}

/// Decodes descriptor bytes produced by [`encode_device_spec`].
pub fn decode_device_spec(bytes: &[u8]) -> Option<notwig_core::dsp::DeviceSpec> {
    let (version, spec): (u32, notwig_core::dsp::DeviceSpec) = bitcode::deserialize(bytes).ok()?;
    (version == DEVICE_DESCRIPTOR_VERSION).then_some(spec)
}

/// Maps a Notwig parameter id onto the stable numeric id used by the ABI.
#[must_use]
pub fn param_id_for(id: notwig_core::ParamId) -> u64 {
    let bytes = id.as_uuid().as_bytes();
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
}

/// Appends note events in the 12-byte real-time ABI format.
///
/// The output vector's capacity is retained between blocks so this does not
/// allocate on the audio thread after preparation.
pub fn encode_note_events(events: &[notwig_core::dsp::devices::NoteEvent], out: &mut Vec<u8>) {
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

