//! Pure `egui` drawing and layout toolkit.
//!
//! This crate owns the UI builder, layout engine, host painter, panel frame
//! bridge, and Notwig's application widgets.

#![forbid(unsafe_code)]

extern crate self as teilbar_ui;

#[macro_export]
macro_rules! ui_scope {
    ($ui:ident.$method:ident($($args:tt)*), $body:block) => {{
        let mut __ui_scope = $ui.$method($($args)*);
        {
            let $ui = &mut __ui_scope;
            $body
        }
        $ui.add(__ui_scope);
    }};
}

pub use bitcode;
pub use host::{UiHost, UiHostFrame, UiHostState, advance_focus, ui_cursor};
pub use paint::{Renderer, Theme as PaintTheme};
pub use style::SurfaceStyle;
pub use ui_builder::{
    PointerButton, Response, Sense, TextState, TextWrapMode, Theme, UiAction, UiAssets, UiBuilder,
    UiCursor, UiFileDrag, UiFontAsset, UiFontFamilyAsset, UiInput, UiPainter, UiStyle,
    UiViewportCommand, Widget, WidgetInfo, WidgetType, WindowState, default_assets, default_style,
    layout_scene, set_default_style, update_assets,
};
pub use ui_layout::{Padding, Scene, UiColor, UiFont, UiShape, UiTextStyle};

pub mod area;
pub mod components;
pub mod extension_ui;
pub mod fine_drag;
pub mod format;
pub mod host;
pub mod line_editor;
pub mod paint;
pub mod palette;
pub mod panel;
pub mod shell_widgets;
pub mod style;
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

pub mod prelude {
    pub use crate::widgets::combo_box;
    pub use crate::{
        Padding, PointerButton, Response, Scene, Sense, SurfaceStyle, TextState, TextWrapMode,
        Theme, UiAction, UiAssets, UiBuilder, UiColor, UiCursor, UiFont, UiFontAsset,
        UiFontFamilyAsset, UiInput, UiPainter, UiShape, UiStyle, UiTextStyle, Widget, WidgetInfo,
        WidgetType, WindowState, default_assets, default_style, layout_scene, set_default_style,
        ui_scope, update_assets,
    };
    pub use crate::{UiHost, UiHostFrame, UiHostState};
}
