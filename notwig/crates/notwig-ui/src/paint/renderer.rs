use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::ui_layout::{
    PlacedKind, PlacedNode, Scene, TextMeasurer, UiColor, UiFont, UiFontFamily, UiNode, UiShape,
};
use egui::emath::{Pos2, Vec2};
use egui::{Color32, Context, FontFamily, FontId, Painter};

use super::Theme;

/// Host-owned egui painter for the no-paint layout core.
#[derive(Clone)]
pub struct Renderer {
    context: Context,
    theme: Theme,
    textures: Arc<Mutex<HashMap<String, egui::TextureHandle>>>,
}

impl Renderer {
    #[must_use]
    pub fn new(context: Context) -> Self {
        Self {
            context,
            theme: Theme::default(),
            textures: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    #[must_use]
    pub fn with_theme(context: Context, theme: Theme) -> Self {
        Self {
            context,
            theme,
            textures: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Returns whether a host texture is already registered under `key`.
    #[must_use]
    pub fn has_texture(&self, key: &str) -> bool {
        self.textures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(key)
    }

    /// Uploads a host texture under a stable key.
    pub fn register_texture(&self, key: impl Into<String>, image: egui::ColorImage) {
        let key = key.into();
        let handle = self
            .context
            .load_texture(&key, image, egui::TextureOptions::LINEAR);
        self.textures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(key, handle);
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
        crate::layout_scene(root, available)
    }

    /// Paints a laid-out scene.
    pub fn paint(&self, scene: &Scene, painter: &Painter) {
        self.paint_translated(scene, painter, Vec2::ZERO);
    }

    /// Paints a laid-out scene at a screen-space offset.
    pub fn paint_translated(&self, scene: &Scene, painter: &Painter, offset: Vec2) {
        let textures = self
            .textures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        paint_node(painter, &scene.root, &self.theme, &textures, offset);
    }
}

impl TextMeasurer for Renderer {
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2 {
        let font_id = ui_font(&self.context, font);
        self.context
            .fonts(|fonts| fonts.layout(text.to_owned(), font_id, Color32::WHITE, wrap_width))
            .size()
    }

    fn row_height(&self, font: &UiFont) -> f32 {
        self.context
            .fonts(|fonts| fonts.row_height(&ui_font(&self.context, font)))
    }
}

fn ui_color(color: UiColor) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

fn ui_font(context: &Context, font: &UiFont) -> FontId {
    let family = match &font.family {
        UiFontFamily::Proportional => FontFamily::Proportional,
        UiFontFamily::Monospace => FontFamily::Monospace,
        UiFontFamily::Name(name) => {
            let named = FontFamily::Name(Arc::from(name.as_str()));
            // Named families are installed asynchronously and a host may not
            // install them at all. epaint panics on an unbound name during
            // tessellation, which happens on the platform draw thread and
            // cannot unwind. Fall back to the proportional family instead.
            if context.fonts(|fonts| fonts.families().contains(&named)) {
                named
            } else {
                FontFamily::Proportional
            }
        }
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
    let font_id = ui_font(painter.ctx(), font);
    painter
        .ctx()
        .fonts(|fonts| fonts.layout(text.to_owned(), font_id, color, wrap_width))
}

fn paint_node(
    painter: &Painter,
    node: &PlacedNode,
    theme: &Theme,
    textures: &HashMap<String, egui::TextureHandle>,
    offset: Vec2,
) {
    let rect = node.rect.translate(offset);
    let painter = painter.with_clip_rect(node.clip_rect.translate(offset).expand(1.0));
    match &node.kind {
        PlacedKind::Container
        | PlacedKind::Scroll { .. }
        | PlacedKind::Spacer
        | PlacedKind::GuestEgui { .. } => {}
        PlacedKind::Shape { shape } => paint_shape(&painter, rect.min, shape, textures),
        PlacedKind::Separator => {
            painter.line_segment(
                [rect.left_center(), rect.right_center()],
                (1.0, theme.border),
            );
        }
        PlacedKind::Label {
            text,
            style,
            align,
            wrap_width,
            ..
        } => {
            let color = ui_color(style.color);
            let galley = layout_galley(&painter, text, &style.font, color, *wrap_width);
            let pos = match align {
                crate::ui_layout::LabelAlign::TopLeft => rect.min,
                crate::ui_layout::LabelAlign::Center => rect.center() - galley.size() / 2.0,
                crate::ui_layout::LabelAlign::LeftCenter => {
                    egui::pos2(rect.left(), rect.center().y - galley.size().y * 0.5)
                }
            };
            painter.galley(pos, galley, color);
        }
        PlacedKind::TextEdit {
            text,
            style,
            appearance,
            cursor,
            anchor,
            focused,
            multiline,
            rows: _,
            hint,
            password,
            wrap_width,
            ..
        } => {
            let frame_rect = rect.expand(appearance.expansion);
            let (stroke_width, stroke_color) = appearance
                .stroke
                .map_or((0.0, Color32::TRANSPARENT), |(color, width)| {
                    (width, ui_color(color))
                });
            paint_frame(
                &painter,
                frame_rect,
                appearance.corner,
                ui_color(appearance.fill),
                (stroke_width, stroke_color),
            );
            let color = ui_color(appearance.text_color);
            let display = if *password {
                "\u{2022}".repeat(text.chars().count())
            } else {
                text.clone()
            };
            let show_hint = display.is_empty() && !*focused;
            let display = hint
                .as_deref()
                .filter(|_| show_hint)
                .unwrap_or(display.as_str());
            let text_color = if show_hint {
                ui_color(appearance.hint_color)
            } else {
                color
            };
            let galley = layout_galley(
                &painter,
                display,
                &style.font,
                text_color,
                wrap_width.min(rect.width() - 8.0).max(1.0),
            );
            let visible_width = (rect.width() - 8.0).max(1.0);
            let cursor_x = galley
                .pos_from_cursor(egui::text::CCursor::new(*cursor))
                .left();
            let scroll_x = if *multiline {
                0.0
            } else {
                (cursor_x - visible_width + 4.0).max(0.0)
            };
            let text_pos = rect.min + Vec2::new(4.0 - scroll_x, 2.0);
            let text_clip = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 4.0, rect.top() + 2.0),
                egui::pos2(rect.right() - 4.0, rect.bottom() - 2.0),
            );
            let text_painter = painter.with_clip_rect(text_clip);
            let selection = (*anchor)
                .filter(|anchor| anchor != cursor)
                .map(|anchor| (anchor.min(*cursor), anchor.max(*cursor)));
            if let Some((start, end)) = selection {
                paint_selection(
                    &text_painter,
                    text_pos,
                    &galley,
                    start,
                    end,
                    theme.selection,
                );
            }
            text_painter.galley(text_pos, galley.clone(), text_color);
            if *focused {
                let cursor_rect = galley.pos_from_cursor(egui::text::CCursor::new(*cursor));
                let x = text_pos.x + cursor_rect.left();
                text_painter.line_segment(
                    [
                        egui::pos2(x, text_pos.y + cursor_rect.top()),
                        egui::pos2(x, text_pos.y + cursor_rect.bottom()),
                    ],
                    (1.0, theme.text),
                );
            }
        }
        PlacedKind::Button {
            text,
            style,
            appearance,
            wrap_width,
            ..
        } => {
            let frame_rect = rect.expand(appearance.expansion);
            let (stroke_width, stroke_color) = appearance
                .stroke
                .map_or((0.0, Color32::TRANSPARENT), |(color, width)| {
                    (width, ui_color(color))
                });
            paint_frame(
                &painter,
                frame_rect,
                appearance.corner,
                ui_color(appearance.fill),
                (stroke_width, stroke_color),
            );
            let galley = layout_galley(
                &painter,
                text,
                &style.font,
                ui_color(appearance.text_color),
                *wrap_width,
            );
            let pos = rect.center() - galley.size() / 2.0;
            painter.galley(pos, galley, ui_color(appearance.text_color));
        }
    }
    for child in &node.children {
        paint_node(&painter, child, theme, textures, offset);
    }
}

fn paint_frame(
    painter: &Painter,
    rect: egui::Rect,
    radius: f32,
    fill: Color32,
    stroke: (f32, Color32),
) {
    painter.add(egui::Shape::Rect(egui::epaint::RectShape::new(
        rect,
        egui::CornerRadius::same(radius as u8),
        fill,
        egui::Stroke::new(stroke.0, stroke.1),
        egui::StrokeKind::Inside,
    )));
}

fn paint_selection(
    painter: &Painter,
    origin: Pos2,
    galley: &egui::Galley,
    start: usize,
    end: usize,
    color: Color32,
) {
    let color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 96);
    let mut char_start = 0;
    for row in &galley.rows {
        let count = row.char_count_including_newline();
        let row_end = char_start + count;
        let visible_end = row_end - usize::from(row.ends_with_newline);
        let from = start.max(char_start);
        let to = end.min(visible_end);
        if from < to {
            let x0 = origin.x + row.pos.x + row.x_offset(from - char_start);
            let x1 = origin.x + row.pos.x + row.x_offset(to - char_start);
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(x0.min(x1), origin.y + row.min_y()),
                    egui::pos2(x0.max(x1), origin.y + row.max_y()),
                ),
                0.0,
                color,
            );
        }
        char_start = row_end;
    }
}

fn paint_shape(
    painter: &Painter,
    origin: Pos2,
    shape: &UiShape,
    textures: &HashMap<String, egui::TextureHandle>,
) {
    let offset = origin.to_vec2();
    match shape {
        UiShape::Rect {
            rect,
            fill,
            stroke,
            corner,
        } => {
            let rect = rect.translate(offset);
            let corner = egui::CornerRadius::same(*corner as u8);
            match (fill, stroke) {
                (Some(fill), Some((color, width))) => {
                    painter.add(egui::Shape::Rect(egui::epaint::RectShape::new(
                        rect,
                        corner,
                        ui_color(*fill),
                        egui::Stroke::new(*width, ui_color(*color)),
                        egui::StrokeKind::Inside,
                    )));
                }
                (Some(fill), None) => {
                    painter.rect_filled(rect, corner, ui_color(*fill));
                }
                (None, Some((color, width))) => {
                    painter.rect_stroke(
                        rect,
                        corner,
                        (*width, ui_color(*color)),
                        egui::StrokeKind::Inside,
                    );
                }
                (None, None) => {}
            }
        }
        UiShape::Line {
            points,
            color,
            width,
        } => {
            let points = points.iter().map(|point| *point + offset).collect();
            painter.add(egui::Shape::line(
                points,
                egui::Stroke::new(*width, ui_color(*color)),
            ));
        }
        UiShape::Circle {
            center,
            radius,
            fill,
            stroke,
        } => {
            let center = *center + offset;
            painter.add(egui::Shape::Circle(egui::epaint::CircleShape {
                center,
                radius: *radius,
                fill: fill.map_or(Color32::TRANSPARENT, ui_color),
                stroke: stroke.map_or(egui::Stroke::NONE, |(color, width)| {
                    egui::Stroke::new(width, ui_color(color))
                }),
            }));
        }
        UiShape::Image { rect, key, tint } => {
            if let Some(texture) = textures.get(key) {
                let rect = rect.translate(offset);
                painter.image(
                    texture.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    ui_color(*tint),
                );
            }
        }
        UiShape::Polygon {
            points,
            fill,
            stroke,
        } => {
            let points: Vec<Pos2> = points.iter().map(|point| *point + offset).collect();
            if let Some(fill) = fill {
                let stroke = stroke.map_or(egui::Stroke::NONE, |(color, width)| {
                    egui::Stroke::new(width, ui_color(color))
                });
                painter.add(egui::Shape::convex_polygon(points, ui_color(*fill), stroke));
            } else if let Some((color, width)) = stroke {
                painter.add(egui::Shape::line(
                    points,
                    egui::Stroke::new(*width, ui_color(*color)),
                ));
            }
        }
    }
}
