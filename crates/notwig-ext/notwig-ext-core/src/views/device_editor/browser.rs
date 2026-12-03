//! Device browser state.

use notwig_core::{DeviceChainId, TrackId};

use crate::shell::AppUiState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceBrowserState {
    pub track_id: TrackId,
    pub chain_id: DeviceChainId,
    pub index: usize,
    pub search: String,
    pub selected: usize,
    pub focus_search: bool,
}

impl AppUiState {
    pub(crate) fn open_device_browser(
        &mut self,
        track_id: TrackId,
        chain_id: DeviceChainId,
        index: usize,
    ) {
        self.device_browser = Some(DeviceBrowserState {
            track_id,
            chain_id,
            index,
            search: String::new(),
            selected: 0,
            focus_search: true,
        });
    }
}
