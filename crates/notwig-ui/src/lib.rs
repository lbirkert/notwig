#![forbid(unsafe_code)]

//! Pure `egui` drawing toolkit.
//!
//! This crate contains reusable controls, the shared palette, drag helpers, and
//! the no-paint layout core. It intentionally has no dependency on
//! `notwig-core` or the extension contracts; core extension views and the
//! musical-time widgets live in `notwig-ext-core`.

pub mod components;
pub mod fine_drag;
pub mod palette;
pub mod ui_builder;
pub mod ui_layout;

pub use components::{
    DB_MAX, DB_MIN, button, divider, draw_stereo_meter, draw_stereo_meter_with_peak, dropdown,
    knob, label, section, toggle, value_drag, volume_fader,
};
pub use ui_builder::{
    Response, Theme, UiAction, UiAssets, UiBuilder, UiFontAsset, UiFontFamilyAsset, UiInput,
    update_assets,
};
