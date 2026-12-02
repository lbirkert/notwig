//! Host-side painting for the no-paint UI layout core.
//!
//! Layout and scene construction live in `notwig-ui-layout`. This crate owns
//! the egui painter adapter, font shaping for paint, and the host theme.

#![forbid(unsafe_code)]

mod renderer;
mod theme;

pub use renderer::Renderer;
pub use theme::Theme;
