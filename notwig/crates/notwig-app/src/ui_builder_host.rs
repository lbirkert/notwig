//! Host-side integration for guest-built UI trees.
//!
//! The app supplies data and a closure that builds a `UiBuilder`; this module
//! lays it out and paints it through the app renderer. It contains no
//! extension-specific data adapters.

use egui::{Painter, Rect};
use notwig_contracts::UiBuilder;

use crate::ui_renderer::Renderer;

/// Paints one caller-built UI tree into a host rectangle.
pub struct UiBuilderHost {
    renderer: Renderer,
}

impl UiBuilderHost {
    /// Creates a host adapter for the given egui context.
    #[must_use]
    pub fn new(context: egui::Context) -> Self {
        Self {
            renderer: Renderer::new(context),
        }
    }

    /// Builds, lays out, and paints a UI tree.
    ///
    /// The caller owns all project/extension data; this function only turns the
    /// resulting builder into a scene and paints it.
    pub fn show(
        &self,
        painter: &Painter,
        rect: Rect,
        build: impl FnOnce(UiBuilder) -> UiBuilder,
    ) -> Rect {
        let builder = build(UiBuilder::new(rect, notwig_contracts::UiInput::default()));
        let scene = self.renderer.layout(&builder.finish(), rect.size());
        self.renderer.paint(&scene, painter);
        Rect::from_min_size(rect.min, scene.size)
    }
}
