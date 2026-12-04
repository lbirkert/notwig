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

pub use style::SurfaceStyle;
pub use ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, WidgetInfo, WidgetType, default_assets, layout_scene,
    update_assets,
};
pub use ui_layout::{Padding, Scene, UiColor, UiFont, UiShape, UiTextStyle};

#[cfg(feature = "paint")]
pub use host::{UiHost, UiHostFrame, UiHostState, advance_focus};
#[cfg(feature = "paint")]
pub use paint::{Renderer, Theme as PaintTheme};
