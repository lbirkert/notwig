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
    marker.rect_filled(
        box_rect,
        if *checked {
            theme.accent
        } else {
            theme.panel_light
        },
        3.0,
    );
    marker.rect_stroke(
        box_rect,
        if *checked { theme.accent } else { theme.grid },
        1.0,
        3.0,
    );
    if *checked {
        marker.line(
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
    marker.rect_filled(track, if *on { theme.accent } else { theme.grid }, 8.0);
    marker.circle(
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
    stack.rect_filled(track, theme.panel_light, 4.0);
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    stack.rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(width * t, size.y)),
        theme.accent,
        4.0,
    );
    stack.circle(
        Pos2::new((width * t).clamp(6.0, width - 6.0), size.y * 0.5),
        6.0,
        Some(theme.text),
        None,
        size,
    );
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
    stack.circle(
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
    stack.line(points, theme.accent, 2.5, size);
    let response = ui.add_with_response(stack, id);
    if response.dragged() {
        let span = (max - min).max(f32::EPSILON);
        *value =
            (*value - response.drag_delta().y * span / 120.0).clamp(min.min(max), max.max(min));
    }
    response
}
