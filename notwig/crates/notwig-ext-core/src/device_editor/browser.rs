//! Device browser state.

use notwig_core::{DeviceChainId, TrackId};

use crate::shell::AppUiState;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DeviceBrowserState {
    pub track_id: TrackId,
    pub chain_id: DeviceChainId,
    pub index: usize,
    pub search: String,
    pub selected: usize,
    pub scroll: f32,
    pub focus_search: bool,
}

impl AppUiState {
    pub fn open_device_browser(
        &mut self,
        track_id: TrackId,
        chain_id: DeviceChainId,
        index: usize,
    ) {
        self.editors.device_browser = Some(DeviceBrowserState {
            track_id,
            chain_id,
            index,
            search: String::new(),
            selected: 0,
            scroll: 0.0,
            focus_search: true,
        });
    }
}
