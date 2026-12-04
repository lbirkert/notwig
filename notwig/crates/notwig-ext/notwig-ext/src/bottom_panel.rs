use std::sync::Arc;

use notwig_ext_api::{
    BottomPanelContext, BottomPanelExtensionRequest, BottomPanelExtensionResponse,
    BottomPanelFrame, BottomPanelHost, EP_NOTWIG_BOTTOM_PANEL, ExtensionCapability, RemoteTarget,
    RuntimeRequest,
};

use crate::compiled::LoadedExtensions;
use crate::host_runtime::HostRuntime;

/// Host-side drawer for extension-rendered bottom panels.
pub struct ExtensionBottomPanelHost {
    loaded: Arc<LoadedExtensions>,
    runtime: HostRuntime,
}

impl ExtensionBottomPanelHost {
    pub(crate) fn new(loaded: Arc<LoadedExtensions>, runtime: HostRuntime) -> Self {
        Self { loaded, runtime }
    }
}

impl BottomPanelHost for ExtensionBottomPanelHost {
    fn draw_bottom_panel(
        &mut self,
        panel_id: &str,
        context: &BottomPanelContext,
    ) -> Option<BottomPanelFrame> {
        let extension = self.loaded.find_bottom_panel(panel_id)?;
        if !extension
            .manifest
            .has_capability(ExtensionCapability::BottomPanel)
        {
            return None;
        }
        extension
            .bottom_panels
            .iter()
            .find(|panel| panel.id == panel_id)?;
        let implementation_id = self.loaded.by_bottom_panel_target.get(panel_id)?;
        let trait_hash = EP_NOTWIG_BOTTOM_PANEL.hash()?;
        let abi_version = EP_NOTWIG_BOTTOM_PANEL.abi_version()?;
        let payload = notwig_ext_api::bitcode::serialize(&BottomPanelExtensionRequest::draw {
            context: context.clone(),
        })
        .ok()?;
        let request = RuntimeRequest {
            target: RemoteTarget::new(implementation_id.clone(), 1),
            trait_hash,
            abi_version,
            method: "draw".to_owned(),
            payload,
        };
        let payload = self
            .runtime
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .start_root(&extension.manifest.id, request)
            .ok()?;
        let response: BottomPanelExtensionResponse =
            notwig_ext_api::bitcode::deserialize(&payload).ok()?;
        let BottomPanelExtensionResponse::draw(result) = response else {
            return None;
        };
        result.ok()
    }
}
