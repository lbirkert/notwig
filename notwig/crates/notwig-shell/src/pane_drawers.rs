//! Host drawers that let core panes run their real drawing through their points.
//!
//! A pane extension receives only `UiBuilder` and `Cx`; its real drawing needs
//! the borrowed `CoreUiState`. The host installs that state for the frame with
//! [`notwig_ext_core::with_core_ui_state`] and registers these drawers in the
//! runtime's shared state. The default pane extensions resolve the drawer from
//! `Cx::state::<PaneDrawers>()` and call it.

use notwig_ui::ui_layout::Padding;
use notwig_ui::{UiFont, UiTextStyle};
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
            fn draw(&self, ui: &mut UiBuilder) {
                let taken = std::mem::replace(
                    ui,
                    UiBuilder::new(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1.0, 1.0)),
                        teilbar_ui::UiInput::default(),
                    ),
                );
                let drawn = core_ui_state::<CoreUiState<'_>, _>(|state| {
                    block_on(self.region.draw(state, taken)).ok()
                });
                if let Some(Some(result)) = drawn {
                    *ui = result;
                }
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
    fn draw(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let _ = block_on(self.region.draw(state, ui));
        });
    }
}

/// Draws the extension bottom panel from the host frame state.
pub(crate) struct ExtensionPanelDrawer;

impl PaneDrawer for ExtensionPanelDrawer {
    fn draw(&self, ui: &mut UiBuilder) {
        core_ui_state::<CoreUiState<'_>, _>(|state| {
            let Some(panel_id) = state.ui.extension_bottom_panel.clone() else {
                return;
            };
            let theme = notwig_ui::Theme::default();
            let width = ui.available_size().x;
            let height = state.ui.extension_panel_height.max(120.0);
            let mut panel = ui.child_sized(egui::vec2(width, height));
            let mut column = panel.column(4.0, Padding::same(6.0));
            let mut header = column.row(8.0, Padding::ZERO);
            header.label_with_style(
                "Extension Panel",
                UiTextStyle {
                    font: UiFont::proportional(13.0),
                    color: theme.text,
                },
            );
            if header
                .button_with_id("extension_bottom_panel.close", "Close")
                .pressed()
            {
                state.ui.close_extension_bottom_panel();
            }
            column.add(header);
            column.guest_egui(
                format!(
                    "{}{panel_id}",
                    crate::views::bottom_panel::EXTENSION_BOTTOM_PANEL_LEAF_PREFIX
                ),
                egui::vec2(width - 12.0, (height - 44.0).max(1.0)),
            );
            panel.add(column);
            ui.add(panel);
        });
    }
}
