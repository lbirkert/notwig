use std::sync::Arc;

use egui::emath::Vec2;
use egui::{Color32, Context, FontFamily, FontId, Painter};
use notwig_ext_core::ui_layout::{
    PlacedKind, PlacedNode, Scene, TextMeasurer, UiColor, UiFont, UiFontFamily, UiNode,
};

use super::Theme;

/// Host-owned egui painter for the no-paint layout core.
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

    /// Lays out a guest/layout-core tree with host text metrics.
    #[must_use]
    pub fn layout(&self, root: &UiNode, available: Vec2) -> Scene {
        Scene::layout(root, available, self)
    }

    /// Paints a laid-out scene.
    pub fn paint(&self, scene: &Scene, painter: &Painter) {
        paint_node(painter, &scene.root, &self.theme);
    }
}

impl TextMeasurer for Renderer {
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2 {
        let font_id = ui_font(font);
        self.context
            .fonts(|fonts| fonts.layout(text.to_owned(), font_id, Color32::WHITE, wrap_width))
            .size()
    }
}

fn ui_color(color: UiColor) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

fn ui_font(font: &UiFont) -> FontId {
    let family = match &font.family {
        UiFontFamily::Proportional => FontFamily::Proportional,
        UiFontFamily::Monospace => FontFamily::Monospace,
        UiFontFamily::Name(name) => FontFamily::Name(Arc::from(name.as_str())),
    };
    FontId::new(font.size, family)
}

fn layout_galley(
    painter: &Painter,
    text: &str,
    font: &UiFont,
    color: Color32,
    wrap_width: f32,
) -> Arc<egui::Galley> {
    painter
        .ctx()
        .fonts(|fonts| fonts.layout(text.to_owned(), ui_font(font), color, wrap_width))
}

fn paint_node(painter: &Painter, node: &PlacedNode, theme: &Theme) {
    let painter = painter.with_clip_rect(node.clip_rect);
    match &node.kind {
        PlacedKind::Container
        | PlacedKind::Scroll { .. }
        | PlacedKind::Spacer
        | PlacedKind::GuestEgui { .. } => {}
        PlacedKind::Separator => {
            painter.line_segment(
                [node.rect.left_center(), node.rect.right_center()],
                (1.0, theme.border),
            );
        }
        PlacedKind::Label {
            text,
            style,
            wrap_width,
        } => {
            let color = ui_color(style.color);
            let galley = layout_galley(&painter, text, &style.font, color, *wrap_width);
            painter.galley(node.rect.min, galley, color);
        }
        PlacedKind::Button {
            text,
            style,
            wrap_width,
            enabled,
            ..
        } => {
            let fill = if *enabled {
                theme.button
            } else {
                theme.button_disabled
            };
            painter.rect_filled(node.rect, egui::CornerRadius::same(3), fill);
            painter.rect_stroke(
                node.rect,
                egui::CornerRadius::same(3),
                (1.0, theme.border),
                egui::StrokeKind::Inside,
            );
            let color = ui_color(style.color);
            let galley = layout_galley(&painter, text, &style.font, color, *wrap_width);
            let pos = node.rect.center() - galley.size() / 2.0;
            painter.galley(pos, galley, color);
        }
    }
    for child in &node.children {
        paint_node(&painter, child, theme);
    }
}
