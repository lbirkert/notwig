//! Immediate-mode widgets built on [`UiBuilder`](crate::UiBuilder).

use egui::emath::{Pos2, Rect, Vec2, vec2};

use crate::ui_layout::{Padding, UiFont, UiTextStyle};
use crate::{Response, Theme, UiBuilder};

fn label_style(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(13.0),
        color: theme.text,
    }
}

/// Draws a checkbox and toggles `checked` when pressed.
pub fn checkbox(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    checked: &mut bool,
) -> Response {
    let theme = Theme::default();
    let mut row = ui.row(6.0, Padding::same(2.0));
    let mut marker = row.stack(Padding::ZERO);
    let box_rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(16.0));
    marker.paint_rect_filled(
        box_rect,
        if *checked {
            theme.accent
        } else {
            theme.panel_light
        },
        3.0,
    );
    marker.paint_rect_stroke(
        box_rect,
        if *checked { theme.accent } else { theme.grid },
        1.0,
        3.0,
    );
    if *checked {
        marker.paint_line(
            vec![
                Pos2::new(3.0, 8.0),
                Pos2::new(6.5, 12.0),
                Pos2::new(13.0, 4.0),
            ],
            theme.panel,
            2.0,
            Vec2::splat(16.0),
        );
    }
    marker.set_min_size(Vec2::splat(16.0));
    row.add(marker);
    row.label_with_style(label, label_style(theme));
    let response = ui.add_with_response(row, id);
    if response.pressed() {
        *checked = !*checked;
    }
    response
}

/// Draws a switch and toggles `on` when pressed.
pub fn switch(ui: &mut UiBuilder, id: impl Into<String>, label: &str, on: &mut bool) -> Response {
    let theme = Theme::default();
    let mut row = ui.row(6.0, Padding::same(2.0));
    let mut marker = row.stack(Padding::ZERO);
    let size = vec2(30.0, 16.0);
    let track = Rect::from_min_size(Pos2::ZERO, size);
    marker.paint_rect_filled(track, if *on { theme.accent } else { theme.grid }, 8.0);
    marker.paint_circle(
        Pos2::new(if *on { 22.0 } else { 8.0 }, 8.0),
        6.0,
        Some(theme.text),
        None,
        size,
    );
    row.add(marker);
    row.label_with_style(label, label_style(theme));
    let response = ui.add_with_response(row, id);
    if response.pressed() {
        *on = !*on;
    }
    response
}

/// Draws a horizontal slider over `min..=max`.
pub fn slider(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    width: f32,
) -> Response {
    let theme = Theme::default();
    let size = vec2(width, 18.0);
    let mut stack = ui.stack(Padding::ZERO);
    let track = Rect::from_min_size(Pos2::ZERO, size);
    stack.paint_rect_filled(track, theme.panel_light, 4.0);
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(width * t, size.y)),
        theme.accent,
        4.0,
    );
    stack.paint_circle(
        Pos2::new((width * t).clamp(6.0, width - 6.0), size.y * 0.5),
        6.0,
        Some(theme.text),
        None,
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if (response.pressed() || response.dragged())
        && let Some(pointer) = ui.input().pointer_pos
        && response.rect.width() > 0.0
    {
        let t = ((pointer.x - response.rect.left()) / response.rect.width()).clamp(0.0, 1.0);
        *value = min + t * span;
    }
    response
}

/// Draws a draggable numeric value.
pub fn drag_value(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f64,
    speed: f64,
) -> Response {
    let theme = Theme::default();
    let mut child = ui.child();
    child.label_with_style(format!("{value:.2}"), label_style(theme));
    let response = ui.add_with_response(child, id);
    if response.dragged() {
        *value += f64::from(ui.input().pointer_delta.x) * speed;
    }
    response
}

/// Draws a rotary knob over `min..=max`.
pub fn knob(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
) -> Response {
    let theme = Theme::default();
    let size = vec2(36.0, 36.0);
    let center = Pos2::new(18.0, 18.0);
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_circle(
        center,
        14.0,
        Some(theme.panel_light),
        Some((theme.grid, 2.0)),
        size,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let start = std::f32::consts::PI * 0.75;
    let end = std::f32::consts::PI * 2.25;
    let angle = start + (end - start) * t;
    let points = (0..=24)
        .map(|step| {
            let step = step as f32 / 24.0;
            let a = start + (angle - start) * step;
            Pos2::new(center.x + 14.0 * a.cos(), center.y + 14.0 * a.sin())
        })
        .collect();
    stack.paint_line(points, theme.accent, 2.5, size);
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if response.dragged() {
        let span = (max - min).max(f32::EPSILON);
        *value =
            (*value - response.drag_delta().y * span / 120.0).clamp(min.min(max), max.max(min));
    }
    response
}

/// Draws a single-line text field.
pub fn text_edit(ui: &mut UiBuilder, id: impl Into<String>, text: &mut String) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let size = vec2(180.0, 24.0);
    let mut stack = ui.stack(Padding::same(4.0));
    let background = Rect::from_min_size(Pos2::ZERO, size);
    stack.paint_rect_filled(background, theme.panel_light, 3.0);
    stack.paint_rect_stroke(background, theme.grid, 1.0, 3.0);
    stack.label_with_style(text.clone(), label_style(theme));
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id.clone());
    if response.pressed() {
        ui.request_focus(id.clone());
    }
    if ui.focused(&id) {
        if ui.input().key_backspace {
            text.pop();
        }
        let typed = ui.input().text.clone();
        text.push_str(&typed);
        if ui.input().key_enter {
            ui.request_focus("");
        }
    }
    response
}

/// Draws a select control with an overlay option list.
///
/// The caller owns the open state so it survives frames.
pub fn select(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let mut row = ui.row(6.0, Padding::same(4.0));
    row.label_with_style(
        options.get(*value).copied().unwrap_or_default(),
        label_style(theme),
    );
    row.label_with_style("v", label_style(theme));
    let response = ui.add_with_response(row, id.clone());
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        if ui.input().key_escape {
            *open = false;
        }
        let list_rect = Rect::from_min_size(
            egui::pos2(response.rect.left(), response.rect.bottom()),
            vec2(
                response.rect.width().max(140.0),
                (options.len() as f32) * 24.0 + 8.0,
            ),
        );
        let mut list = ui.child_at(list_rect);
        list.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            theme.panel,
            3.0,
        );
        for (index, option) in options.iter().enumerate() {
            if list
                .button_with_id(format!("{id}.option.{index}"), *option)
                .pressed()
            {
                *value = index;
                *open = false;
            }
        }
        ui.overlay(list, list_rect);
    }
    response
}

/// Adds a tooltip overlay when `response` is hovered.
pub fn tooltip(ui: &mut UiBuilder, response: &Response, text: &str) {
    if !response.hovered() {
        return;
    }
    let theme = Theme::default();
    let pos = ui
        .input()
        .pointer_pos
        .map_or(response.rect.center(), |pointer| pointer + vec2(12.0, 12.0));
    let rect = Rect::from_min_size(pos, vec2(200.0, 20.0));
    let mut tip = ui.child_at(rect);
    tip.label_with_style(text, label_style(theme));
    ui.overlay(tip, rect);
}

/// Draws a vertical scrollbar over `0..=max_offset`.
pub fn scrollbar(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    offset: &mut f32,
    viewport: f32,
    content: f32,
    height: f32,
) -> Response {
    let theme = Theme::default();
    let size = vec2(10.0, height);
    let mut stack = ui.stack(Padding::ZERO);
    let track = Rect::from_min_size(Pos2::ZERO, size);
    stack.paint_rect_filled(track, theme.panel_light, 5.0);
    let visible = (viewport / content.max(1.0)).clamp(0.0, 1.0);
    let thumb_height = (height * visible).max(24.0).min(height);
    let max_offset = (content - viewport).max(0.0);
    let t = if max_offset > 0.0 {
        (*offset / max_offset).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = (height - thumb_height) * t;
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::new(0.0, thumb_top), vec2(10.0, thumb_height)),
        theme.text_muted,
        5.0,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if (response.dragged() || response.pressed())
        && let Some(pointer) = ui.input().pointer_pos
        && height > thumb_height
        && max_offset > 0.0
    {
        let t = ((pointer.y - response.rect.top()) / (height - thumb_height)).clamp(0.0, 1.0);
        *offset = t * max_offset;
    }
    response
}

/// Draws a movable window overlay. The caller owns the screen rect.
pub fn window(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut UiBuilder),
) {
    let theme = Theme::default();
    let id = id.into();
    let mut panel = ui.child_at(*rect);
    let size = rect.size();
    let background = Rect::from_min_size(Pos2::ZERO, size);
    panel.paint_rect_filled(background, theme.panel, 4.0);
    panel.paint_rect_stroke(background, theme.grid, 1.0, 4.0);
    let mut title_row = panel.row(6.0, Padding::same(6.0));
    title_row.label_with_style(title, label_style(theme));
    let response = panel.add_with_response(title_row, format!("{id}.title"));
    if response.dragged() {
        *rect = rect.translate(response.drag_delta());
    }
    let mut content = panel.column(4.0, Padding::same(6.0));
    build(&mut content);
    panel.add(content);
    panel.set_min_size(size);
    ui.overlay(panel, *rect);
}
