use egui::Color32;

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
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            text: Color32::from_rgb(235, 237, 242),
            text_muted: Color32::from_rgb(148, 153, 166),
            panel: Color32::from_rgb(23, 24, 29),
            panel_light: Color32::from_rgb(31, 33, 39),
            border: Color32::from_rgb(44, 47, 56),
            accent: Color32::from_rgb(255, 166, 66),
            accent_dim: Color32::from_rgb(138, 86, 32),
            button: Color32::from_rgb(31, 33, 39),
            button_hover: Color32::from_rgb(54, 54, 60),
            button_disabled: Color32::from_rgb(23, 24, 29),
        }
    }
}
