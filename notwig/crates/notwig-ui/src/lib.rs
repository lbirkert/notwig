#![forbid(unsafe_code)]

//! Pure `egui` drawing and layout toolkit.
//!
//! Notwig's layout core and painters come from `teilbar-ui`. This crate keeps
//! the application's own widgets and its widget geometry defaults.

pub use teilbar_ui::*;

pub mod area;
pub mod components;
pub mod extension_ui;
pub mod fine_drag;
pub mod format;
pub mod line_editor;
pub mod palette;
pub mod shell_widgets;
pub mod timeline_grid;
pub mod ui_builder;
pub mod ui_layout;
pub mod waveform;
pub mod widgets;

/// The style Notwig uses for guest-built trees.
#[must_use]
pub fn notwig_style() -> UiStyle {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.slider_width = 120.0;
    style.spacing.interact_size.y = 24.0;
    style.spacing.combo_width = 180.0;
    UiStyle::from_egui_style(style)
}

/// Installs a style derived from the host's egui style for new `UiBuilder`s.
pub fn configure_style(style: egui::Style) {
    set_default_style(UiStyle::from_egui_style(style));
}

/// Installs Notwig's widget geometry as the default for new `UiBuilder`s.
pub fn configure_defaults() {
    set_default_style(notwig_style());
}

/// Installs the shared theme, fonts, and style before the first frame.
pub fn configure(ctx: &egui::Context) {
    shell_widgets::theme::apply(ctx);
    configure_style((*ctx.style()).clone());
}

pub use ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, WidgetInfo, WidgetType, layout_scene, update_assets,
};
pub use ui_layout::UiShape;
