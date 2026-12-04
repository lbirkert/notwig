//! Host-side painting for the no-paint UI layout core.
//!
//! Layout and scene construction live in `notwig_ext_core::ui_layout`. This module owns
//! the egui painter adapter, font shaping for paint, and the host theme.

mod renderer;
mod theme;

pub use renderer::Renderer;
pub use theme::Theme;
