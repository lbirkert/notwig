#![forbid(unsafe_code)]

//! Pure `egui` drawing and layout toolkit for Teilbar.
//!
//! This crate contains the shared palette, drag helpers, the no-paint layout
//! core, and the `UiBuilder` immediate-mode model. It has no dependency on the
//! extension runtime or any application crate. Domain-aware widgets live in
//! the host's own UI crate.

pub mod fine_drag;
#[cfg(feature = "paint")]
pub mod host;
#[cfg(feature = "paint")]
pub mod paint;
pub mod palette;
#[cfg(feature = "panel")]
pub mod panel;
pub mod style;
pub mod ui_builder;
pub mod ui_layout;
#[cfg(feature = "widgets")]
pub mod widgets;

pub use bitcode;
pub use style::SurfaceStyle;
pub use ui_builder::{
    PointerButton, Response, Sense, TextState, TextWrapMode, Theme, UiAction, UiAssets, UiBuilder,
    UiCursor, UiFileDrag, UiFontAsset, UiFontFamilyAsset, UiInput, UiPainter, UiStyle,
    UiViewportCommand, Widget, WidgetInfo, WidgetType, WindowState, default_assets, default_style,
    layout_scene, set_default_style, update_assets,
};

/// Builds a child container, runs a block against it, then adds it to the
/// parent.
///
/// The first argument must be a method call on the builder binding that
/// produces a child builder, such as `ui.column(...)`, `ui.row(...)`, or
/// `ui.styled_column(...)`. Inside the block, `ui` is rebound to the child, so
/// nesting keeps the same name:
///
/// ```ignore
/// ui_scope!(ui.column(8.0, Padding::same(12.0)), {
///     ui.label("Hello");
///     ui.button("Press");
///
///     ui_scope!(ui.row(4.0, Padding::ZERO), {
///         ui.label("Left");
///         ui.label("Right");
///     });
/// });
/// ```
///
/// The expansion is inline, so `.await`, `?`, and `return` inside the block
/// behave as they would in the surrounding function. If the block exits early,
/// the partially built child is dropped instead of being added.
#[macro_export]
macro_rules! ui_scope {
    ($ui:ident.$method:ident($($args:tt)*), $body:block) => {{
        let mut __teilbar_ui_scope = $ui.$method($($args)*);
        {
            let $ui = &mut __teilbar_ui_scope;
            $body
        }
        $ui.add(__teilbar_ui_scope);
    }};
}

pub use ui_layout::{Padding, Scene, UiColor, UiFont, UiShape, UiTextStyle};

#[cfg(feature = "paint")]
pub use host::{UiHost, UiHostFrame, UiHostState, advance_focus, ui_cursor};
#[cfg(feature = "paint")]
pub use paint::{Renderer, Theme as PaintTheme};

/// Common UI types, styles and layout helpers.
///
/// Re-exported by `teilbar::prelude` when the umbrella crate's `ui` feature is
/// enabled, so extension authors only need one import.
pub mod prelude {
    pub use crate::{
        Padding, PointerButton, Response, Scene, Sense, SurfaceStyle, TextState, TextWrapMode,
        Theme, UiAction, UiAssets, UiBuilder, UiColor, UiCursor, UiFont, UiFontAsset,
        UiFontFamilyAsset, UiInput, UiPainter, UiShape, UiStyle, UiTextStyle, Widget, WidgetInfo,
        WidgetType, WindowState, default_assets, default_style, layout_scene, set_default_style,
        ui_scope, update_assets,
    };

    #[cfg(feature = "widgets")]
    pub use crate::widgets::combo_box;
    #[cfg(feature = "paint")]
    pub use crate::{UiHost, UiHostFrame, UiHostState};
}
