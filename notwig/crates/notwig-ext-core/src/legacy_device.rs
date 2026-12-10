//! Adapts Notwig's device trait to Teilbar's real-time device ABI.

use std::sync::Mutex;

use crate::DeviceExtension as LegacyDevice;
use crate::device::{encode_device_spec, param_id_for};
use notwig_core::note;

/// Wraps a legacy device implementation in the Teilbar device interface.
pub struct LegacyDeviceAdapter<D> {
    inner: Mutex<D>,
    spec: notwig_core::dsp::DeviceSpec,
}

impl<D: LegacyDevice + 'static> LegacyDeviceAdapter<D> {
    /// Creates one adapter around a fresh legacy device.
    #[must_use]
    pub fn new(inner: D) -> Self {
        let spec = D::spec();
        Self {
            inner: Mutex::new(inner),
            spec,
        }
    }
}

impl<D: LegacyDevice + 'static> ::teilbar_ext::DeviceExtension for LegacyDeviceAdapter<D> {
    fn descriptor(&self) -> Vec<u8> {
        encode_device_spec(&self.spec)
    }

    fn prepare(
        &mut self,
        sample_rate: u32,
        _block_size: u32,
    ) -> Result<(), ::teilbar_ext::ExtensionError> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .prepare(sample_rate, 2);
        Ok(())
    }

    fn latency(&self) -> u32 {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .latency()
    }

    fn set_param(&mut self, id: u64, value: f32) -> Result<(), ::teilbar_ext::ExtensionError> {
        let Some(param) = self
            .spec
            .params
            .iter()
            .find(|param| param_id_for(param.id) == id)
        else {
            return Ok(());
        };
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .set_param(param.id, f64::from(value));
        Ok(())
    }

    fn process(
        &mut self,
        _frames: u32,
        _channels: u32,
        samples: &mut [f32],
        events: &[u8],
        _sample_position: u64,
    ) -> Result<(), ::teilbar_ext::ExtensionError> {
        for event in events.chunks_exact(note::NOTE_EVENT_BYTES) {
            if let Some(event) = note::decode_note_event(event) {
                self.inner
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .note_event(event);
            }
        }
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .process(samples);
        Ok(())
    }
}
