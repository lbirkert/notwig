//! Runtime construction and host adapters for extension panels.

use std::sync::Arc;

use notwig_ext_core::device_panel::{
    DevicePanelHost, DevicePanelKey, context::DeviceDrawContext, panel_frame::PanelFrame,
};
use notwig_ext_core::{
    AudioSubEditorContext, AudioSubEditorFrame, AudioSubEditorHost, AudioSubEditorKey,
    BottomPanelContext, BottomPanelFrame, BottomPanelHost, BottomPanelKey,
};
use teilbar::{Runtime, RuntimeConfig};

/// Builds the in-process runtime with the core pack declared by the host.
pub(crate) fn build_runtime(_root: &std::path::Path) -> Option<Arc<Runtime>> {
    use notwig_ext_core::PACK;
    Runtime::builder(RuntimeConfig::default())
        .add_internal(PACK, notwig_ext_core::build)
        .add_internal(notwig_ui::UI_PACK, notwig_ui::build_ui)
        .build()
        .ok()
        .map(Arc::new)
}

/// Draws extension panels by resolving keyed implementations from a runtime.
pub(crate) struct NativePanelHost {
    runtime: Arc<Runtime>,
}

impl NativePanelHost {
    pub(crate) fn new(runtime: Arc<Runtime>) -> Self {
        Self { runtime }
    }
}

impl AudioSubEditorHost for NativePanelHost {
    fn draw_audio_sub_editor(
        &mut self,
        editor_id: &str,
        context: &AudioSubEditorContext,
    ) -> Option<AudioSubEditorFrame> {
        let cx = self.runtime.context();
        let handle = cx.try_extension(AudioSubEditorKey(editor_id))?;
        handle.draw(&cx, context.clone()).ok()
    }
}

impl BottomPanelHost for NativePanelHost {
    fn draw_bottom_panel(
        &mut self,
        panel_id: &str,
        context: &BottomPanelContext,
    ) -> Option<BottomPanelFrame> {
        let cx = self.runtime.context();
        let handle = cx.try_extension(BottomPanelKey(panel_id))?;
        handle.draw(&cx, context.clone()).ok()
    }
}

impl DevicePanelHost for NativePanelHost {
    fn draw_device_panel(
        &mut self,
        type_id: &str,
        context: &DeviceDrawContext,
    ) -> Option<PanelFrame> {
        let cx = self.runtime.context();
        let handle = cx.try_extension(DevicePanelKey(type_id))?;
        handle.draw(&cx, context.clone()).ok()
    }
}
