//! Host adapters for extension-drawn panels using Teilbar typed points.

use std::sync::Arc;

use notwig_contracts::{AudioSubEditorEp, BottomPanelEp, DevicePanelEp};
use notwig_core::extension_audio::AudioSubEditorHost;
use notwig_core::extension_bottom::BottomPanelHost;
use notwig_core::{
    AudioSubEditorContext, AudioSubEditorFrame, BottomPanelContext, BottomPanelFrame,
};

use notwig_core::{DeviceDrawContext, DevicePanelHost, PanelFrame};
use teilbar::{Runtime, RuntimeConfig};

/// Draws extension panels by resolving typed implementations from a runtime.
pub(crate) struct TeilbarPanelHost {
    runtime: Arc<Runtime>,
}

impl TeilbarPanelHost {
    pub(crate) fn new(runtime: Arc<Runtime>) -> Self {
        Self { runtime }
    }
}

/// Builds a runtime with the panel points declared by the host.
pub(crate) fn build_runtime(root: &std::path::Path) -> Option<Arc<Runtime>> {
    use notwig_contracts::PACK;
    let builder = Runtime::builder(RuntimeConfig::default()).add_internal(PACK, |pack| {
        pack.defines(notwig_contracts::CommandsEp);
        pack.defines(AudioSubEditorEp);
        pack.defines(BottomPanelEp);
        pack.defines(DevicePanelEp);
    });
    let builder = teilbar_container::add_directory(builder, root).ok()?;
    builder.build().ok().map(Arc::new)
}

impl AudioSubEditorHost for TeilbarPanelHost {
    fn draw_audio_sub_editor(
        &mut self,
        editor_id: &str,
        context: &AudioSubEditorContext,
    ) -> Option<AudioSubEditorFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions(AudioSubEditorEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor.id() == editor_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}

impl BottomPanelHost for TeilbarPanelHost {
    fn draw_bottom_panel(
        &mut self,
        panel_id: &str,
        context: &BottomPanelContext,
    ) -> Option<BottomPanelFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions(BottomPanelEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor.id == panel_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}

impl DevicePanelHost for TeilbarPanelHost {
    fn draw_device_panel(
        &mut self,
        type_id: &str,
        context: &DeviceDrawContext,
    ) -> Option<PanelFrame> {
        let cx = self.runtime.context();
        for handle in cx.extensions(DevicePanelEp).ok()? {
            let descriptor = self.runtime.block_on(handle.descriptor()).ok()?;
            if descriptor == type_id {
                return self.runtime.block_on(handle.draw(context.clone())).ok();
            }
        }
        None
    }
}
