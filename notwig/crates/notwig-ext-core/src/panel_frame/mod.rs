pub use crate::extensions::extension_panel::panel_frame::*;

mod bridge;
pub use bridge::{apply_theme, run_frame, set_param_normalized, set_param_value};

/// Runs one guest egui frame for a bottom panel.
pub fn run_bottom_panel_frame(
    context: &egui::Context,
    input: notwig_ext_core::PanelInput,
    theme: &notwig_ext_core::ThemeSnapshot,
    mut draw: impl FnMut(&mut egui::Ui) -> notwig_ext_core::BottomPanelResponse,
) -> Result<notwig_ext_core::BottomPanelFrame, crate::ExtensionError> {
    let mut response = notwig_ext_core::BottomPanelResponse::none();
    let panel = bridge::run_frame(context, input, theme, |ui| {
        response = draw(ui);
    });
    let frame = notwig_ext_core::BottomPanelFrame {
        panel,
        effect: response.effect,
    };
    frame.validate().map_err(crate::ExtensionError::new)?;
    Ok(frame)
}

/// Runs one guest egui frame for an audio sub-editor.
pub fn run_audio_sub_editor_frame(
    context: &egui::Context,
    input: notwig_ext_core::PanelInput,
    theme: &notwig_ext_core::ThemeSnapshot,
    mut draw: impl FnMut(&mut egui::Ui) -> notwig_ext_core::AudioSubEditorResponse,
) -> Result<notwig_ext_core::AudioSubEditorFrame, crate::ExtensionError> {
    let mut response = notwig_ext_core::AudioSubEditorResponse::none();
    let panel = bridge::run_frame(context, input, theme, |ui| {
        response = draw(ui);
    });
    let frame = notwig_ext_core::AudioSubEditorFrame {
        panel,
        effect: response.effect,
        clipboard: response.clipboard.clone(),
    };
    frame.validate().map_err(crate::ExtensionError::new)?;
    Ok(frame)
}
