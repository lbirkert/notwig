use egui::Color32;
use notwig_ui::palette;

/// Colors used by the renderer's core widgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub text: Color32,
    pub text_muted: Color32,
    pub panel: Color32,
    pub panel_light: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub accent_dim: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub button_disabled: Color32,
    pub extreme_bg: Color32,
    pub grid: Color32,
    pub grid_strong: Color32,
    pub selection: Color32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            text: palette::TEXT_PRIMARY,
            text_muted: palette::TEXT_MUTED,
            panel: palette::PANEL,
            panel_light: palette::PANEL_LIGHT,
            border: palette::GRID,
            accent: palette::ACCENT,
            accent_dim: palette::ACCENT_DIM,
            button: palette::PANEL_LIGHT,
            button_hover: Color32::from_rgb(54, 54, 60),
            button_disabled: palette::PANEL,
            extreme_bg: palette::EXTREME_BG,
            grid: palette::GRID,
            grid_strong: palette::GRID_STRONG,
            selection: palette::SELECTION,
        }
    }
}
