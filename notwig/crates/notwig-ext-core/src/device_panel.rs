//! Device panel extension definition.

use crate::PACK;
use teilbar::prelude::*;

/// Extension-drawn device panel keyed by device type id.
#[teilbar_ext_trait]
pub trait DevicePanel {
    async fn descriptor(&self, cx: &ExtensionContext) -> Result<String, ExtensionError>;

    async fn draw(
        &self,
        cx: &ExtensionContext,
        context: crate::extensions::DeviceDrawContext,
    ) -> Result<notwig_ext_core::PanelFrame, ExtensionError>;
}

/// Host point id for device panels.
#[teilbar_ext_point(PACK, DevicePanel, count = 0..)]
pub struct DevicePanelEp;

/// Registers the device panel point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(DevicePanelEp);
}

pub mod context {
    use std::collections::BTreeMap;

    use notwig_core::{ParamId, ParamValue};
    use serde::{Deserialize, Serialize};

    use crate::device_panel::geometry::Color;
    use crate::device_panel::panel_frame::PanelInput;

    /// Host theme colors copied into the guest for one panel frame.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ThemeSnapshot {
        /// Primary accent color.
        pub accent: Color,
        /// Dimmed accent for inactive highlights.
        pub accent_dim: Color,
        /// Playhead and transport marker.
        pub playhead: Color,
        /// Base panel background.
        pub panel: Color,
        /// Raised panel and widget background.
        pub panel_light: Color,
        /// Timeline lane background.
        pub lane: Color,
        /// Primary grid line.
        pub grid: Color,
        /// Emphasized grid line and hover background.
        pub grid_strong: Color,
        /// Primary text.
        pub text: Color,
        /// Secondary and disabled text.
        pub text_muted: Color,
        /// Selection fill.
        pub selection: Color,
        /// Audio clip fill.
        pub clip_audio: Color,
        /// MIDI clip fill.
        pub clip_midi: Color,
    }

    impl Default for ThemeSnapshot {
        fn default() -> Self {
            Self {
                accent: Color::rgb(255, 166, 66),
                accent_dim: Color::rgb(138, 86, 32),
                playhead: Color::rgb(255, 110, 90),
                panel: Color::rgb(23, 24, 29),
                panel_light: Color::rgb(31, 33, 39),
                lane: Color::rgb(27, 29, 35),
                grid: Color::rgb(44, 47, 56),
                grid_strong: Color::rgb(62, 66, 78),
                text: Color::rgb(235, 237, 242),
                text_muted: Color::rgb(148, 153, 166),
                selection: Color::rgb(255, 210, 120),
                clip_audio: Color::rgb(62, 142, 189),
                clip_midi: Color::rgb(126, 170, 96),
            }
        }
    }

    /// Input and output peaks measured for one device during the latest block.
    #[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
    pub struct DeviceMeterSnapshot {
        /// Left-channel peak before the device.
        pub input_peak_l: f32,
        /// Right-channel peak before the device.
        pub input_peak_r: f32,
        /// Left-channel peak after the device.
        pub output_peak_l: f32,
        /// Right-channel peak after the device.
        pub output_peak_r: f32,
    }

    /// Everything the host supplies for one device panel frame.
    ///
    /// The guest receives this serialized before it draws and must not retain it
    /// beyond the draw call. Cache per-instance UI state on the device, keyed by
    /// [`device_id`](Self::device_id).
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    pub struct DeviceDrawContext {
        /// Stable identity of this device instance.
        pub device_id: String,
        /// Device type id.
        pub type_id: String,
        /// User-facing device name.
        pub name: String,
        /// Engine sample rate.
        pub sample_rate: u32,
        /// Panel width in points.
        pub width: f32,
        /// Panel height in points.
        pub height: f32,
        /// Whether the device is selected.
        pub selected: bool,
        /// Whether the device is bypassed.
        pub bypassed: bool,
        /// Current parameter values by id.
        pub params: BTreeMap<ParamId, ParamValue>,
        /// Active host theme.
        pub theme: ThemeSnapshot,
        /// Pointer, keyboard, and focus snapshot for the panel path.
        #[serde(default)]
        pub input: PanelInput,
        /// Latest input/output peaks measured by the engine.
        #[serde(default)]
        pub meter: DeviceMeterSnapshot,
    }
}

pub mod cursor {
    pub use ::teilbar_ui::panel::cursor::*;
}

pub mod geometry {
    pub use ::teilbar_ui::panel::geometry::*;
}

pub mod panel {
    pub use ::teilbar_ui::panel::actions::*;
}

/// Host that draws an extension device panel.
pub trait DevicePanelHost: Send + Sync {
    fn draw_device_panel(
        &mut self,
        type_id: &str,
        context: &DeviceDrawContext,
    ) -> Option<PanelFrame>;
}

pub mod panel_frame {
    pub use ::teilbar_ui::panel::panel_frame::*;
}

pub use context::*;
pub use cursor::*;
pub use geometry::*;
pub use panel::*;
pub use panel_frame::*;
