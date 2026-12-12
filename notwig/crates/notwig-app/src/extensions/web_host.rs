//! Browser host adapters backed by `teilbar-web`.

use std::sync::Arc;

use BottomPanelHost;
use notwig_core::dsp::devices::{DeviceProcessor, Latency, ProcessContext, ProcessStatus};
use notwig_core::dsp::graph::{CompiledPlan, GraphError, PlanDevice};
use notwig_core::dsp::{DeviceFactory, DeviceSpec};
use notwig_core::{DeviceDrawContext, DevicePanelHost, ParamId, ParamValue};
use notwig_ext_core::audio_editor::AudioSubEditorHost;
use notwig_ext_core::device::{decode_device_spec, encode_note_events, param_id_for};
use notwig_ext_core::{
    AudioSubEditorContext, AudioSubEditorDescriptor, AudioSubEditorFrame, BottomPanelContext,
    BottomPanelFrame, CommandContext, CommandDescriptor, CommandEffect, PanelFrame,
};
use notwig_ext_core::{AudioSubEditorEp, BottomPanelEp, CommandKey, DevicePanelEp};
use teilbar_web::{WebDevice, WebRuntime, WebRuntimeBuilder};

/// Loads browser packages into a Teilbar runtime.
pub(crate) fn build_runtime(packages: &[teilbar_web::BrowserPack]) -> Option<WebRuntime> {
    let mut builder = WebRuntimeBuilder::new();
    for package in packages {
        builder = builder.add_wasm_bytes(package.id(), package.browser_wasm());
    }
    builder.build().ok()
}

/// Typed-call host adapters for browser extensions.
pub(crate) struct WebTypedHost {
    runtime: Arc<WebRuntime>,
}

impl WebTypedHost {
    pub(crate) fn new(runtime: Arc<WebRuntime>) -> Self {
        Self { runtime }
    }

    pub(crate) fn clone_ref(host: &Self) -> Self {
        Self {
            runtime: Arc::clone(&host.runtime),
        }
    }

    pub(crate) fn commands(&self) -> Vec<CommandDescriptor> {
        let cx = self.runtime.context();
        let Ok(handles) = cx.extensions::<CommandKey<'_>>() else {
            return Vec::new();
        };
        handles
            .into_iter()
            .filter_map(|handle| self.runtime.block_on(handle.descriptor()).ok())
            .collect()
    }

    pub(crate) fn audio_sub_editors(&self) -> Vec<AudioSubEditorDescriptor> {
        let cx = self.runtime.context();
        let Ok(handles) = cx.extensions_of(AudioSubEditorEp) else {
            return Vec::new();
        };
        handles
            .into_iter()
            .filter_map(|handle| self.runtime.block_on(handle.descriptor()).ok())
            .collect()
    }

    pub(crate) fn execute_command(
        &self,
        id: &str,
        context: &CommandContext,
    ) -> Result<CommandEffect, String> {
        let cx = self.runtime.context();
        let handles = cx
            .extensions::<CommandKey<'_>>()
            .map_err(|error| error.to_string())?;
        for handle in handles {
            let descriptor = self
                .runtime
                .block_on(handle.descriptor())
                .map_err(|error| error.to_string())?;
            if descriptor.id == id {
                return self
                    .runtime
                    .block_on(handle.execute(context.clone()))
                    .map_err(|error| error.to_string());
            }
        }
        Err(format!("Unknown extension command: {id}"))
    }

    pub(crate) fn specs(&self) -> Vec<DeviceSpec> {
        self.runtime
            .devices()
            .into_iter()
            .filter_map(|(_, bytes)| decode_device_spec(&bytes))
            .collect()
    }

    pub(crate) fn factory(&self) -> Arc<dyn DeviceFactory> {
        Arc::new(WebDeviceFactory {
            runtime: Arc::clone(&self.runtime),
        })
    }

    pub(crate) fn update_assets(&self, bytes: &[u8]) {
        let _ = self.runtime.update_assets(bytes);
    }
}

impl AudioSubEditorHost for WebTypedHost {
    fn draw_audio_sub_editor(
        &mut self,
        editor_id: &str,
        context: &AudioSubEditorContext,
    ) -> Option<AudioSubEditorFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions_of(AudioSubEditorEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor.id() == editor_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}

impl BottomPanelHost for WebTypedHost {
    fn draw_bottom_panel(
        &mut self,
        panel_id: &str,
        context: &BottomPanelContext,
    ) -> Option<BottomPanelFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions_of(BottomPanelEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor.id == panel_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}

impl DevicePanelHost for WebTypedHost {
    fn draw_device_panel(
        &mut self,
        type_id: &str,
        context: &DeviceDrawContext,
    ) -> Option<PanelFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions_of(DevicePanelEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor == type_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}

struct WebDeviceFactory {
    runtime: Arc<WebRuntime>,
}

impl std::fmt::Debug for WebDeviceFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebDeviceFactory").finish_non_exhaustive()
    }
}

impl DeviceFactory for WebDeviceFactory {
    fn create(
        &self,
        _plan: &CompiledPlan,
        device: &PlanDevice,
    ) -> Option<Box<dyn DeviceProcessor>> {
        let instance = self.runtime.device(&device.type_id)?.clone();
        Some(Box::new(WebDeviceProcessor {
            device: instance,
            events: Vec::new(),
        }))
    }
}

struct WebDeviceProcessor {
    device: WebDevice,
    events: Vec<u8>,
}

impl DeviceProcessor for WebDeviceProcessor {
    fn prepare(
        &mut self,
        config: notwig_core::dsp::devices::RenderConfig,
    ) -> Result<(), GraphError> {
        self.events.reserve(1024);
        self.device
            .prepare(config.sample_rate, config.max_block_size as u32)
            .map_err(|error| GraphError::DeviceError {
                reason: error.to_string(),
            })
    }

    fn reset(&mut self) {}

    fn set_param(&mut self, id: ParamId, value: &ParamValue) {
        let Some(value) = value.as_f64() else {
            return;
        };
        let _ = self.device.set_param(param_id_for(id), value as f32);
    }

    fn process(
        &mut self,
        ctx: &ProcessContext<'_>,
        audio: &mut [f32],
        events: &[notwig_core::dsp::devices::NoteEvent],
    ) -> ProcessStatus {
        encode_note_events(events, &mut self.events);
        let frames = u32::try_from(audio.len() / 2).unwrap_or(0);
        let status = self
            .device
            .process(frames, 2, audio, &self.events, ctx.sample_position);
        ProcessStatus {
            overloaded: status.is_err(),
            produced_silence: false,
        }
    }

    fn latency(&self) -> Latency {
        Latency {
            samples: self.device.latency().unwrap_or(0),
        }
    }
}
