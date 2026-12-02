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
    pub button: Color32,
    pub button_disabled: Color32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            text: Color32::from_rgb(220, 220, 220),
            text_muted: Color32::from_rgb(150, 150, 150),
            panel: Color32::from_rgb(30, 30, 30),
            panel_light: Color32::from_rgb(45, 45, 45),
            border: Color32::from_rgb(80, 80, 80),
            accent: Color32::from_rgb(80, 140, 255),
            button: Color32::from_rgb(55, 55, 55),
            button_disabled: Color32::from_rgb(40, 40, 40),
        }
    }
}
