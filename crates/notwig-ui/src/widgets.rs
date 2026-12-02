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

/// Draws a single-line text field.
pub fn text_edit(ui: &mut UiBuilder, id: impl Into<String>, text: &mut String) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let size = vec2(180.0, 24.0);
    let mut stack = ui.stack(Padding::same(4.0));
    let background = Rect::from_min_size(Pos2::ZERO, size);
    stack.rect_filled(background, theme.panel_light, 3.0);
    stack.rect_stroke(background, theme.grid, 1.0, 3.0);
    stack.label_with_style(text.clone(), label_style(theme));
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
        list.rect_filled(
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
