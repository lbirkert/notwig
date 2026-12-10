//! Host drawers that let core panes run their real drawing through their points.
//!
//! A pane extension receives only `UiBuilder` and `Cx`; its real drawing needs
//! the borrowed `CoreUiState`. The host installs that state for the frame with
//! [`notwig_ext_core::with_core_ui_state`] and registers these drawers in the
//! runtime's shared state. The default pane extensions resolve the drawer from
//! `Cx::state::<PaneDrawers>()` and call it.

use std::sync::Arc;

use notwig_ext_core::{PaneDrawer, block_on, core_ui_state};
use teilbar_ui::UiBuilder;

use crate::regions::{
    ArrangerRegion, AudioEditorBottomPanelRegion, AutomationEditorRegion, DeviceEditorRegion,
    MidiEditorBottomPanelRegion, SidebarRegion, WindowsRegion,
};
use crate::ui_state::CoreUiState;

macro_rules! region_drawer {
    ($name:ident, $trait:ident) => {
        pub(crate) struct $name {
            region: Arc<dyn $trait>,
        }

        impl $name {
            pub(crate) fn new(region: Arc<dyn $trait>) -> Self {
                Self { region }
            }
        }

        impl PaneDrawer for $name {
            fn draw(&self, ui: UiBuilder) -> UiBuilder {
                let child = ui.child();
                let drawn = core_ui_state::<CoreUiState<'_>, _>(|state| {
                    block_on(self.region.draw(state, child)).ok()
                });
                let mut ui = ui;
                if let Some(Some(child)) = drawn {
                    ui.add(child);
                }
                ui
            }
        }
    };
}

region_drawer!(SidebarDrawer, SidebarRegion);
region_drawer!(ArrangerDrawer, ArrangerRegion);
region_drawer!(AudioEditorDrawer, AudioEditorBottomPanelRegion);
region_drawer!(MidiDrawer, MidiEditorBottomPanelRegion);
region_drawer!(DeviceEditorDrawer, DeviceEditorRegion);
region_drawer!(AutomationEditorDrawer, AutomationEditorRegion);

/// Draws the modal windows through their registered shell implementation.
pub(crate) struct WindowsDrawer {
    region: Arc<dyn WindowsRegion>,
}

impl WindowsDrawer {
    pub(crate) fn new(region: Arc<dyn WindowsRegion>) -> Self {
        Self { region }
    }
}

impl PaneDrawer for WindowsDrawer {
    fn draw(&self, ui: UiBuilder) -> UiBuilder {
        let mut ui = ui;
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let _ = block_on(self.region.draw(state, &mut ui));
        });
        ui
    }
}
