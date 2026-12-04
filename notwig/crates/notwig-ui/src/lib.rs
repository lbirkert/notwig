#![forbid(unsafe_code)]

//! Pure `egui` drawing and layout toolkit.
//!
//! This crate contains the shared palette, drag helpers, the no-paint layout
//! core, and the `UiBuilder` immediate-mode model. It intentionally has no
//! dependency on `notwig-core`, `notwig-ext-api`, or `egui::Ui`. Domain-aware
//! widgets live in `notwig-ext-api` and the core extension views live in
//! `notwig-ext-core`.

pub mod fine_drag;
pub mod palette;
pub mod ui_builder;
pub mod ui_layout;
pub mod widgets;

pub use ui_builder::{
    Response, TextState, Theme, UiAction, UiAssets, UiBuilder, UiCursor, UiFontAsset,
    UiFontFamilyAsset, UiInput, WidgetInfo, WidgetType, layout_scene, update_assets,
};
pub use ui_layout::UiShape;
