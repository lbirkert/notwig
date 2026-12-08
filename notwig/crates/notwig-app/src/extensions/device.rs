//! Bridges Teilbar's real-time devices into Notwig's audio graph.

use std::collections::BTreeMap;
use std::sync::Arc;

use notwig_contracts::device::{decode_device_spec, encode_note_events, param_id_for};
use notwig_core::dsp::devices::{
    DeviceProcessor, Latency, ProcessContext, ProcessStatus, RenderConfig,
};
use notwig_core::dsp::graph::{CompiledPlan, GraphError, PlanDevice};
use notwig_core::dsp::{DeviceFactory, DeviceSpec};
use notwig_core::{ParamId, ParamValue};
use teilbar::Runtime;
use teilbar::teilbar_ext::SharedDevice;

/// Creates processors for devices registered in a Teilbar runtime.
pub(crate) struct TeilbarDeviceFactory {
    runtime: Arc<Runtime>,
    specs: BTreeMap<String, DeviceSpec>,
}

impl TeilbarDeviceFactory {
    pub(crate) fn new(runtime: Arc<Runtime>) -> Self {
        let specs = runtime
            .devices()
            .into_iter()
            .filter_map(|descriptor| {
                decode_device_spec(&descriptor.descriptor).map(|spec| (descriptor.type_id, spec))
            })
            .collect();
        Self { runtime, specs }
    }
}

impl std::fmt::Debug for TeilbarDeviceFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TeilbarDeviceFactory")
            .field("devices", &self.specs.len())
            .field("runtime", &"Runtime")
            .finish()
    }
}

impl DeviceFactory for TeilbarDeviceFactory {
    fn create(
        &self,
        _plan: &CompiledPlan,
        device: &PlanDevice,
    ) -> Option<Box<dyn DeviceProcessor>> {
        if !self.specs.contains_key(&device.type_id) {
            return None;
        }
        let instance = self.runtime.device_instance(&device.type_id)?;
        Some(Box::new(TeilbarDeviceProcessor {
            device: instance,
            channels: 2,
            events: Vec::new(),
        }))
    }
}

struct TeilbarDeviceProcessor {
    device: SharedDevice,
    channels: u32,
    events: Vec<u8>,
}

impl DeviceProcessor for TeilbarDeviceProcessor {
    fn prepare(&mut self, config: RenderConfig) -> Result<(), GraphError> {
        self.channels = u32::from(config.channels.max(1));
        self.events.reserve(1024);
        self.device
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .prepare(config.sample_rate, config.max_block_size as u32)
            .map_err(|error| GraphError::DeviceError {
                reason: error.to_string(),
            })
    }

    fn reset(&mut self) {}

    fn set_param(&mut self, param_id: ParamId, value: &ParamValue) {
        let Some(value) = value.as_f64() else {
            return;
        };
        let _ = self
            .device
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .set_param(param_id_for(param_id), value as f32);
    }

    fn process(
        &mut self,
        ctx: &ProcessContext<'_>,
        audio: &mut [f32],
        events: &[notwig_core::dsp::devices::NoteEvent],
    ) -> ProcessStatus {
        encode_note_events(events, &mut self.events);
        let frames = u32::try_from(audio.len() / self.channels as usize).unwrap_or(0);
        let status = self
            .device
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .process(
                frames,
                self.channels,
                audio,
                &self.events,
                ctx.sample_position,
            );
        ProcessStatus {
            overloaded: status.is_err(),
            produced_silence: false,
        }
    }

    fn latency(&self) -> Latency {
        Latency {
            samples: self
                .device
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .latency(),
        }
    }
}
