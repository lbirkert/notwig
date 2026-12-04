use serde::{Deserialize, Serialize};

use super::geometry::Color;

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
