use egui::Context;
use emath::{Rect, Vec2};

use crate::{Scene, Theme, UiNode};

/// Host-owned layout and paint tree backed by egui text metrics.
#[derive(Clone)]
pub struct Renderer {
    context: Context,
    theme: Theme,
}

impl Renderer {
    #[must_use]
    pub fn new(context: Context) -> Self {
        Self {
            context,
            theme: Theme::default(),
        }
    }

    #[must_use]
    pub fn with_theme(context: Context, theme: Theme) -> Self {
        Self { context, theme }
    }

    #[must_use]
    pub fn context(&self) -> &Context {
        &self.context
    }

    #[must_use]
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    #[must_use]
    pub fn layout(&self, root: &UiNode, available: Vec2) -> Scene {
        Scene::layout(root, &self.theme, available, &self.context)
    }

    pub fn paint(&self, scene: &Scene, painter: &egui::Painter) {
        scene.paint(painter, &self.theme);
    }

    #[must_use]
    pub fn layout_rect(&self, root: &UiNode, rect: Rect) -> Scene {
        self.layout(root, rect.size())
    }
}
