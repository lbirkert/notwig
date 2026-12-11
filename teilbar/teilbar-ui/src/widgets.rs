//! Immediate-mode widgets built on [`UiBuilder`](crate::UiBuilder).

use egui::emath::{Pos2, Rect, Vec2, vec2};

use crate::ui_layout::{Padding, UiColor, UiFont, UiLayer, UiNode, UiTextStyle};
use crate::{Response, TextState, UiBuilder, WidgetInfo, WidgetType};

fn egui_color(color: egui::Color32) -> UiColor {
    crate::ui_builder::ui_color_from_egui(color)
}

fn widget_state(ui: &UiBuilder, id: &str, rect: Rect) -> crate::ui_builder::InteractionState {
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| rect.contains(pointer));
    let active =
        (hovered && ui.input().pointer_pressed) || ui.input().active_id.as_deref() == Some(id);
    let focused = ui.input().focus_id.as_deref() == Some(id);
    let clicked = active && hovered && ui.input().pointer_released;
    crate::ui_builder::InteractionState {
        enabled: ui.is_enabled(),
        hovered,
        active,
        focused,
        clicked,
    }
}

fn widget_visuals(ui: &UiBuilder, id: &str, rect: Rect) -> egui::style::WidgetVisuals {
    crate::ui_builder::interaction_visuals(ui.style().egui_style(), widget_state(ui, id, rect))
}

fn paint_hover_background(
    ui: &mut UiBuilder,
    response: &Response,
    visuals: &egui::style::WidgetVisuals,
    corner: f32,
) {
    if !response.hovered() {
        return;
    }
    ui.set_cursor_icon(crate::UiCursor::PointingHand);
    ui.paint_rect_at(
        response.rect.min,
        Rect::from_min_size(Pos2::ZERO, response.rect.size()),
        Some(egui_color(visuals.weak_bg_fill)),
        None,
        corner,
    );
}

fn label_style(ui: &UiBuilder) -> UiTextStyle {
    let mut style = ui.style().body.clone();
    style.color = egui_color(ui.style().egui_style.visuals.widgets.inactive.text_color());
    style
}

fn menu_frame(ui: &UiBuilder) -> (UiColor, Option<(UiColor, f32)>, f32) {
    let style = ui.style().egui_style();
    let visuals = &style.visuals;
    (
        egui_color(visuals.panel_fill),
        Some((
            egui_color(visuals.widgets.noninteractive.bg_stroke.color),
            visuals.widgets.noninteractive.bg_stroke.width,
        )),
        f32::from(visuals.menu_corner_radius.nw),
    )
}

/// Draws a checkbox and toggles `checked` when pressed.
pub fn checkbox(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    checked: &mut bool,
) -> Response {
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let icon_width = style.spacing.icon_width;
    let icon_spacing = style.spacing.icon_spacing;
    let min_height = style.spacing.interact_size.y;
    let body = ui.style().body.clone();
    let text_size = ui.measure_text(label, &body, f32::INFINITY);
    let size = vec2(
        icon_width + icon_spacing + text_size.x,
        min_height.max(text_size.y),
    );
    let origin = ui.next_widget_position();
    let rect = Rect::from_min_size(origin, size);
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| rect.contains(pointer));
    let active = hovered && ui.input().pointer_pressed
        || ui.input().active_id.as_deref() == Some(id.as_str());
    let focused = ui.input().focus_id.as_deref() == Some(id.as_str());
    let clicked = active && hovered && ui.input().pointer_released;
    let visuals = crate::ui_builder::interaction_visuals(
        &style,
        crate::ui_builder::InteractionState {
            enabled: ui.is_enabled(),
            hovered,
            active,
            focused,
            clicked,
        },
    );
    let text_color = crate::ui_builder::ui_color_from_egui(visuals.text_color());
    let text_style = UiTextStyle {
        color: text_color,
        ..body
    };

    let response = ui.add_with_response(
        {
            let mut ui = ui.row_centered_visual(icon_spacing, Padding::ZERO);
            ui.set_min_size(size);
            ui.add({
                let mut ui = ui.stack(Padding::ZERO);
                ui.set_min_size(vec2(icon_width, size.y));
                let big = Rect::from_center_size(
                    Pos2::new(icon_width * 0.5, size.y * 0.5),
                    Vec2::splat(icon_width),
                )
                .expand(visuals.expansion);
                ui.paint_rect(
                    big,
                    Some(crate::ui_builder::ui_color_from_egui(visuals.bg_fill)),
                    (visuals.bg_stroke.width > 0.0).then(|| {
                        (
                            crate::ui_builder::ui_color_from_egui(visuals.bg_stroke.color),
                            visuals.bg_stroke.width,
                        )
                    }),
                    f32::from(visuals.corner_radius.nw),
                );
                if *checked {
                    let small = Rect::from_center_size(
                        big.center(),
                        Vec2::splat(style.spacing.icon_width_inner),
                    );
                    ui.paint_line(
                        vec![
                            Pos2::new(small.left(), small.center().y),
                            Pos2::new(small.center().x, small.bottom()),
                            Pos2::new(small.right(), small.top()),
                        ],
                        crate::ui_builder::ui_color_from_egui(visuals.fg_stroke.color),
                        visuals.fg_stroke.width,
                        size,
                    );
                }
                ui
            });
            ui.label_with_style(label, text_style);
            ui
        },
        id.clone(),
    );
    let mut response = ui.keyboard_activate(response);
    if hovered {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Checkbox,
        label: Some(label.to_owned()),
        enabled: ui.is_enabled(),
        selected: Some(*checked),
    });
    if response.clicked() {
        *checked = !*checked;
        response.changed = true;
    }
    response
}

/// Draws a radio button. The caller owns the selected state.
pub fn radio_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    checked: bool,
) -> Response {
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let icon_width = style.spacing.icon_width;
    let icon_spacing = style.spacing.icon_spacing;
    let min_height = style.spacing.interact_size.y;
    let body = ui.style().body.clone();
    let text_size = ui.measure_text(label, &body, f32::INFINITY);
    let size = vec2(
        icon_width + icon_spacing + text_size.x,
        min_height.max(text_size.y),
    );
    let origin = ui.next_widget_position();
    let rect = Rect::from_min_size(origin, size);
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| rect.contains(pointer));
    let active = hovered && ui.input().pointer_pressed
        || ui.input().active_id.as_deref() == Some(id.as_str());
    let focused = ui.input().focus_id.as_deref() == Some(id.as_str());
    let clicked = active && hovered && ui.input().pointer_released;
    let visuals = crate::ui_builder::interaction_visuals(
        &style,
        crate::ui_builder::InteractionState {
            enabled: ui.is_enabled(),
            hovered,
            active,
            focused,
            clicked,
        },
    );
    let text_color = crate::ui_builder::ui_color_from_egui(visuals.text_color());
    let text_style = UiTextStyle {
        color: text_color,
        ..body
    };

    let response = ui.add_with_response(
        {
            let mut ui = ui.row_centered_visual(icon_spacing, Padding::ZERO);
            ui.set_min_size(size);
            ui.add({
                let mut ui = ui.stack(Padding::ZERO);
                ui.set_min_size(vec2(icon_width, size.y));
                let center = Pos2::new(icon_width * 0.5, size.y * 0.5);
                ui.paint_circle(
                    center,
                    icon_width * 0.5 + visuals.expansion,
                    Some(crate::ui_builder::ui_color_from_egui(visuals.bg_fill)),
                    (visuals.bg_stroke.width > 0.0).then(|| {
                        (
                            crate::ui_builder::ui_color_from_egui(visuals.bg_stroke.color),
                            visuals.bg_stroke.width,
                        )
                    }),
                    vec2(icon_width, size.y),
                );
                if checked {
                    ui.paint_circle(
                        center,
                        style.spacing.icon_width_inner / 3.0,
                        Some(crate::ui_builder::ui_color_from_egui(
                            visuals.fg_stroke.color,
                        )),
                        None,
                        vec2(icon_width, size.y),
                    );
                }
                ui
            });
            ui.label_with_style(label, text_style);
            ui
        },
        id.clone(),
    );
    let response = ui.keyboard_activate(response);
    if hovered {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::RadioButton,
        label: Some(label.to_owned()),
        enabled: ui.is_enabled(),
        selected: Some(checked),
    });
    response
}

/// Draws a selectable label with the egui selected-state colors.
pub fn selectable_label(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &str,
    selected: bool,
) -> Response {
    ui.button_selectable_with_id(id, text, selected)
}

/// Draws a horizontal progress bar.
pub fn progress_bar(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    progress: f32,
    width: f32,
) -> Response {
    let visuals = ui.style().egui_style.visuals.clone();
    let height = ui.style().egui_style.spacing.interact_size.y;
    let progress = progress.clamp(0.0, 1.0);
    let width = if width > 0.0 {
        width
    } else {
        ui.available_width().max(96.0)
    };
    let size = vec2(width, height);
    let radius = height * 0.5;
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        crate::ui_layout::UiColor::rgba(
            visuals.extreme_bg_color.r(),
            visuals.extreme_bg_color.g(),
            visuals.extreme_bg_color.b(),
            visuals.extreme_bg_color.a(),
        ),
        radius,
    );
    let filled = (width * progress).max(height.min(width));
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(filled, height)),
        crate::ui_layout::UiColor::rgba(
            visuals.selection.bg_fill.r(),
            visuals.selection.bg_fill.g(),
            visuals.selection.bg_fill.b(),
            visuals.selection.bg_fill.a(),
        ),
        radius,
    );
    stack.set_min_size(size);
    ui.add_with_response(stack, id)
}

/// Draws an animated loading spinner.
pub fn spinner(ui: &mut UiBuilder, id: impl Into<String>, size: f32) -> Response {
    let color = ui.style().egui_style.visuals.strong_text_color();
    let color = UiColor::rgba(color.r(), color.g(), color.b(), color.a());
    let time = ui.input().time;
    let size = vec2(size, size);
    let radius = (size.y * 0.5 - 2.0).max(1.0);
    let center = Pos2::new(size.x * 0.5, size.y * 0.5);
    let n_points = (radius.round() as u32).clamp(8, 128);
    let start_angle = time * std::f64::consts::TAU;
    let end_angle = start_angle + 240_f64.to_radians() * time.sin();
    let points = (0..n_points)
        .map(|index| {
            let t = f64::from(index) / f64::from(n_points);
            let angle = start_angle + (end_angle - start_angle) * t;
            let (sin, cos) = angle.sin_cos();
            Pos2::new(
                center.x + radius * cos as f32,
                center.y + radius * sin as f32,
            )
        })
        .collect();
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_line(points, color, 3.0, size);
    stack.set_min_size(size);
    ui.add_with_response(stack, id)
}

/// Draws a switch and toggles `on` when pressed.
pub fn switch(ui: &mut UiBuilder, id: impl Into<String>, label: &str, on: &mut bool) -> Response {
    let id = id.into();
    let interact = ui.style().egui_style.spacing.interact_size;
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), interact),
    );
    let on_color = egui_color(ui.style().egui_style.visuals.selection.bg_fill);
    let off_color = egui_color(visuals.bg_fill);
    let knob_color = egui_color(visuals.fg_stroke.color);
    let response = ui.add_with_response(
        {
            let mut ui = ui.row_centered_visual(2.0, Padding::ZERO);
            ui.add({
                let mut ui = ui.stack(Padding::ZERO);
                let size = vec2(30.0, 16.0);
                let track = Rect::from_min_size(Pos2::ZERO, size);
                ui.paint_rect_filled(track, if *on { on_color } else { off_color }, 8.0);
                ui.paint_circle(
                    Pos2::new(if *on { 22.0 } else { 8.0 }, 8.0),
                    6.0,
                    Some(knob_color),
                    None,
                    size,
                );
                ui
            });
            ui.label_with_style(label, label_style(&ui));
            ui
        },
        id,
    );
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
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let spacing = style.spacing.clone();
    let thickness = ui
        .text_style_height(&ui.style().body)
        .max(spacing.interact_size.y);
    let width = if width > 0.0 {
        width
    } else {
        spacing.slider_width
    };
    let size = vec2(width, thickness);
    let origin = ui.next_widget_position();
    let rect = Rect::from_min_size(origin, size);
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| rect.contains(pointer));
    let active = hovered && ui.input().pointer_pressed
        || ui.input().active_id.as_deref() == Some(id.as_str());
    let focused = ui.input().focus_id.as_deref() == Some(id.as_str());
    let clicked = active && hovered && ui.input().pointer_released;
    let visuals = crate::ui_builder::interaction_visuals(
        &style,
        crate::ui_builder::InteractionState {
            enabled: ui.is_enabled(),
            hovered,
            active,
            focused,
            clicked,
        },
    );
    let rail_center = size.y * 0.5;
    let rail_half = spacing.slider_rail_height * 0.5;
    let rail_rect = Rect::from_min_max(
        Pos2::new(0.0, rail_center - rail_half),
        Pos2::new(width, rail_center + rail_half),
    );
    let corner = f32::from(style.visuals.widgets.inactive.corner_radius.nw);
    let handle_radius = thickness / 2.5;
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let usable = (width - handle_radius * 2.0).max(1.0);
    let center_x = (handle_radius + usable * t).clamp(handle_radius, width - handle_radius);
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        rail_rect,
        crate::ui_builder::ui_color_from_egui(style.visuals.widgets.inactive.bg_fill),
        corner,
    );
    if style.visuals.slider_trailing_fill {
        stack.paint_rect_filled(
            Rect::from_min_max(
                rail_rect.min,
                Pos2::new((center_x + corner).min(width), rail_rect.max.y),
            ),
            crate::ui_builder::ui_color_from_egui(style.visuals.selection.bg_fill),
            corner,
        );
    }
    stack.paint_circle(
        Pos2::new(center_x, size.y * 0.5),
        handle_radius + visuals.expansion,
        Some(crate::ui_builder::ui_color_from_egui(visuals.bg_fill)),
        Some((
            crate::ui_builder::ui_color_from_egui(visuals.fg_stroke.color),
            visuals.fg_stroke.width,
        )),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id.clone());
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Slider,
        label: None,
        enabled: ui.is_enabled(),
        selected: None,
    });
    if response.hovered() || response.dragged() {
        ui.set_cursor_icon(crate::UiCursor::ResizeHorizontal);
    }
    if response.focused {
        let step = span / 100.0;
        if ui.input().key_left || ui.input().key_down {
            *value = (*value - step).clamp(min.min(max), max.max(min));
        }
        if ui.input().key_right || ui.input().key_up {
            *value = (*value + step).clamp(min.min(max), max.max(min));
        }
    }
    if (response.pressed() || response.dragged())
        && let Some(pointer) = ui.input().pointer_pos
        && response.rect.width() > 0.0
    {
        let t = ((pointer.x - response.rect.left() - handle_radius) / usable).clamp(0.0, 1.0);
        *value = min + t * span;
    }
    response
}

/// Draws a bipolar pan slider with a centre line and orange handle.
pub fn pan_slider(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    width: f32,
) -> Response {
    let id = id.into();
    let height = ui.style().egui_style.spacing.interact_size.y;
    let size = vec2(width, height);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let radius = height / 2.5;
    let mut stack = ui.stack(Padding::ZERO);
    let centre = width * 0.5;
    stack.paint_line(
        vec![Pos2::new(centre, 2.0), Pos2::new(centre, size.y - 2.0)],
        egui_color(visuals.bg_stroke.color),
        visuals.bg_stroke.width,
        size,
    );
    let t = value.midpoint(1.0).clamp(0.0, 1.0);
    let center_x = (width * t).clamp(radius, (width - radius).max(radius));
    stack.paint_circle(
        Pos2::new(center_x, size.y * 0.5),
        radius + visuals.expansion,
        Some(egui_color(visuals.bg_fill)),
        Some((egui_color(visuals.fg_stroke.color), visuals.fg_stroke.width)),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id.clone());
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Slider,
        label: None,
        enabled: ui.is_enabled(),
        selected: None,
    });
    if response.hovered() || response.dragged() {
        ui.set_cursor_icon(crate::UiCursor::ResizeHorizontal);
    }
    if (response.pressed() || response.dragged())
        && let Some(pointer) = ui.input().pointer_pos
        && response.rect.width() > 0.0
    {
        let usable = (response.rect.width() - radius * 2.0).max(1.0);
        let t = ((pointer.x - response.rect.left() - radius) / usable).clamp(0.0, 1.0);
        *value = t * 2.0 - 1.0;
    }
    response
}

/// Draws a vertical slider over `min..=max`.
pub fn vertical_slider(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    height: f32,
) -> Response {
    let id = id.into();
    let width = ui.style().egui_style.spacing.interact_size.y;
    let size = vec2(width, height);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let rail_width = ui.style().egui_style.spacing.slider_rail_height;
    let corner = f32::from(
        ui.style()
            .egui_style
            .visuals
            .widgets
            .inactive
            .corner_radius
            .nw,
    );
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(
            Pos2::new((size.x - rail_width) * 0.5, 0.0),
            vec2(rail_width, height),
        ),
        egui_color(ui.style().egui_style.visuals.widgets.inactive.bg_fill),
        corner,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let radius = width / 2.5 + visuals.expansion;
    let center_y = ((height - radius) - t * (height - radius * 2.0)).max(radius);
    stack.paint_circle(
        Pos2::new(size.x * 0.5, center_y),
        radius,
        Some(egui_color(visuals.bg_fill)),
        Some((egui_color(visuals.fg_stroke.color), visuals.fg_stroke.width)),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if response.hovered() || response.dragged() {
        ui.set_cursor_icon(crate::UiCursor::ResizeVertical);
    }
    if (response.pressed() || response.dragged())
        && let Some(pointer) = ui.input().pointer_pos
        && response.rect.height() > 0.0
    {
        let usable = (response.rect.height() - radius * 2.0).max(1.0);
        let t = ((response.rect.bottom() - radius - pointer.y) / usable).clamp(0.0, 1.0);
        *value = min + t * span;
    }
    response
}

/// Draws a vertical fader with a fill and handle line.
pub fn fader(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    height: f32,
) -> Response {
    let id = id.into();
    let width = ui.style().egui_style.spacing.interact_size.y;
    let size = vec2(width, height);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let rail_width = ui.style().egui_style.spacing.slider_rail_height;
    let corner = f32::from(
        ui.style()
            .egui_style
            .visuals
            .widgets
            .inactive
            .corner_radius
            .nw,
    );
    let left = (size.x - rail_width) * 0.5;
    let right = size.x.midpoint(rail_width);
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::new(left, 0.0), vec2(rail_width, height)),
        egui_color(ui.style().egui_style.visuals.widgets.inactive.bg_fill),
        corner,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let radius = width / 2.5;
    let center_y = ((height - radius) - t * (height - radius * 2.0)).max(radius);
    stack.paint_rect_filled(
        Rect::from_min_max(Pos2::new(left, center_y), Pos2::new(right, height)),
        egui_color(ui.style().egui_style.visuals.selection.bg_fill),
        corner,
    );
    stack.paint_line(
        vec![Pos2::new(left, center_y), Pos2::new(right, center_y)],
        egui_color(visuals.fg_stroke.color),
        visuals.fg_stroke.width,
        size,
    );
    stack.paint_circle(
        Pos2::new(size.x * 0.5, center_y),
        radius + visuals.expansion,
        Some(egui_color(visuals.bg_fill)),
        Some((egui_color(visuals.fg_stroke.color), visuals.fg_stroke.width)),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if response.hovered() || response.dragged() {
        ui.set_cursor_icon(crate::UiCursor::ResizeVertical);
    }
    if (response.pressed() || response.dragged())
        && let Some(pointer) = ui.input().pointer_pos
        && response.rect.height() > 0.0
    {
        let usable = (response.rect.height() - radius * 2.0).max(1.0);
        let t = ((response.rect.bottom() - radius - pointer.y) / usable).clamp(0.0, 1.0);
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
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let mut text_style = ui.style().body.clone();
    if let Some(font) = style.text_styles.get(&style.drag_value_text_style) {
        text_style.font = crate::ui_builder::ui_font_from_egui(font);
    }
    text_style.color = egui_color(style.visuals.widgets.inactive.text_color());
    let text = format!("{value:.2}");
    let padding = style.spacing.button_padding;
    let text_width = ui.measure_text(&text, &text_style, f32::INFINITY).x;
    let size = vec2(text_width + padding.x * 2.0, style.spacing.interact_size.y);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect(
        Rect::from_min_size(Pos2::ZERO, size),
        Some(egui_color(visuals.weak_bg_fill)),
        Some((egui_color(visuals.bg_stroke.color), visuals.bg_stroke.width)),
        f32::from(visuals.corner_radius.nw),
    );
    stack.add({
        let mut ui = ui.column(0.0, Padding::symmetric(padding.x, padding.y));
        ui.label_with_style(text, text_style);
        ui
    });
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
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
    let id = id.into();
    let size = vec2(36.0, 36.0);
    let center = Pos2::new(size.x * 0.5, size.y * 0.5);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_circle(
        center,
        14.0,
        Some(egui_color(visuals.bg_fill)),
        Some((
            egui_color(visuals.bg_stroke.color),
            visuals.bg_stroke.width.max(1.0),
        )),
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
    stack.paint_line(
        points,
        egui_color(visuals.fg_stroke.color),
        visuals.fg_stroke.width.max(2.0),
        size,
    );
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
    text_edit_sized(
        ui,
        id,
        text,
        ui.style().egui_style.spacing.text_edit_width,
        false,
    )
}

/// Draws a text field with an explicit width.
pub fn text_edit_sized(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
) -> Response {
    let rows = if multiline { 4 } else { 1 };
    text_edit_rows(ui, id, text, desired_width, multiline, rows)
}

fn text_edit_appearance(
    style: &egui::Style,
    focused: bool,
    hovered: bool,
) -> crate::ui_layout::TextEditAppearance {
    let visuals = crate::ui_builder::interaction_visuals(
        style,
        crate::ui_builder::InteractionState {
            enabled: true,
            hovered,
            focused,
            ..crate::ui_builder::InteractionState::default()
        },
    );
    let stroke = if focused {
        Some((
            crate::ui_builder::ui_color_from_egui(style.visuals.selection.stroke.color),
            style.visuals.selection.stroke.width,
        ))
    } else if visuals.bg_stroke.width > 0.0 {
        Some((
            crate::ui_builder::ui_color_from_egui(visuals.bg_stroke.color),
            visuals.bg_stroke.width,
        ))
    } else {
        None
    };
    crate::ui_layout::TextEditAppearance {
        fill: crate::ui_builder::ui_color_from_egui(style.visuals.text_edit_bg_color()),
        stroke,
        corner: f32::from(visuals.corner_radius.nw),
        expansion: visuals.expansion,
        text_color: crate::ui_builder::ui_color_from_egui(
            style.visuals.widgets.inactive.text_color(),
        ),
        hint_color: crate::ui_builder::ui_color_from_egui(style.visuals.weak_text_color()),
    }
}

/// Draws a text field with explicit width, multiline mode, and visible rows.
pub fn text_edit_rows(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
    rows: usize,
) -> Response {
    let egui_style = ui.style().egui_style.clone();
    let style = ui.style().body.clone();
    let id = id.into();
    let focused = ui.focused(&id);
    let known_state = ui.input().text_states.contains_key(&id);
    let mut state = ui.text_state(&id);
    let char_count = text.chars().count();
    if !known_state {
        state.cursor = char_count;
    }
    state.cursor = state.cursor.min(char_count);
    if let Some(anchor) = state.anchor {
        state.anchor = Some(anchor.min(char_count));
    }
    if focused {
        edit_text(ui, text, &mut state, multiline);
    }
    let appearance = text_edit_appearance(&egui_style, focused, false);
    let node = UiNode::text_edit(
        text.clone(),
        style.clone(),
        state.cursor,
        state.anchor,
        focused,
        multiline,
        rows,
        desired_width,
    )
    .with_text_edit_appearance(appearance);
    let response = ui.add_widget_with_response(node, id.clone());
    let final_appearance = text_edit_appearance(&egui_style, response.focused, response.hovered);
    if let Some(node) = ui.nodes_last_mut()
        && let crate::ui_layout::UiKind::TextEdit {
            appearance: current,
            ..
        } = &mut node.kind
    {
        *current = final_appearance;
    }
    ui.set_last_text_edit_hovered(response.hovered || response.focused);
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::Text);
    }
    if response.pressed() || response.dragged() {
        ui.request_focus(id.clone());
        if let Some(pointer) = ui.input().pointer_pos {
            let local_x = pointer.x - response.rect.left() - 4.0;
            let next = cursor_at_x(ui, text, &style, local_x);
            if response.pressed() {
                if ui.input().pointer_double_clicked {
                    let (start, end) = word_range_at(ui, text, &style, local_x);
                    state.anchor = Some(start);
                    state.cursor = end;
                } else {
                    let shift = ui.input().shift;
                    state.anchor = if shift {
                        state.anchor.or(Some(state.cursor))
                    } else {
                        Some(next)
                    };
                    state.cursor = next;
                }
            } else {
                state.cursor = next;
            }
        }
    }
    if focused && ui.input().key_enter && !multiline {
        ui.request_focus("");
    }
    ui.set_text_state(id, state);
    response
}

/// Draws a text field with hint text shown while empty and unfocused.
pub fn text_edit_hint(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    hint: &str,
) -> Response {
    text_edit_with_options(
        ui,
        id,
        text,
        ui.style().egui_style.spacing.text_edit_width,
        false,
        Some(hint),
        false,
    )
}

/// Draws a multiline text field with hint text shown while empty and unfocused.
pub fn text_edit_rows_hint(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    hint: &str,
    rows: usize,
) -> Response {
    text_edit_full(
        ui,
        id,
        text,
        ui.style().egui_style.spacing.text_edit_width,
        true,
        Some(hint),
        false,
        None,
        rows,
    )
}

/// Draws a password field that masks its contents.
pub fn text_edit_password(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
) -> Response {
    text_edit_with_options(
        ui,
        id,
        text,
        ui.style().egui_style.spacing.text_edit_width,
        false,
        None,
        true,
    )
}

fn text_edit_with_options(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
    hint: Option<&str>,
    password: bool,
) -> Response {
    let rows = if multiline { 4 } else { 1 };
    text_edit_full(
        ui,
        id,
        text,
        desired_width,
        multiline,
        hint,
        password,
        None,
        rows,
    )
}

/// Draws a text field that stops accepting characters at `limit`.
pub fn text_edit_char_limit(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    limit: usize,
) -> Response {
    text_edit_full(
        ui,
        id,
        text,
        ui.style().egui_style.spacing.text_edit_width,
        false,
        None,
        false,
        Some(limit),
        1,
    )
}

#[allow(clippy::too_many_arguments)]
fn text_edit_full(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
    hint: Option<&str>,
    password: bool,
    char_limit: Option<usize>,
    rows: usize,
) -> Response {
    let style = label_style(ui);
    let id = id.into();
    let focused = ui.focused(&id);
    let known_state = ui.input().text_states.contains_key(&id);
    let mut state = ui.text_state(&id);
    let char_count = text.chars().count();
    if !known_state {
        state.cursor = char_count;
    }
    state.cursor = state.cursor.min(char_count);
    if let Some(anchor) = state.anchor {
        state.anchor = Some(anchor.min(char_count));
    }
    if focused {
        edit_text(ui, text, &mut state, multiline);
    }
    if let Some(limit) = char_limit
        && text.chars().count() > limit
    {
        text.truncate(char_to_byte(text, limit));
        state.cursor = state.cursor.min(limit);
        if let Some(anchor) = state.anchor {
            state.anchor = Some(anchor.min(limit));
        }
    }
    let node = UiNode::text_edit_with_options(
        text.clone(),
        style.clone(),
        state.cursor,
        state.anchor,
        focused,
        multiline,
        rows,
        desired_width,
        hint.map(str::to_owned),
        password,
    );
    let response = ui.add_widget_with_response(node, id.clone());
    ui.set_last_text_edit_hovered(response.hovered || response.focused);
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::Text);
    }
    if response.pressed() || response.dragged() {
        ui.request_focus(id.clone());
        if let Some(pointer) = ui.input().pointer_pos {
            let local_x = pointer.x - response.rect.left() - 4.0;
            let next = cursor_at_x(ui, text, &style, local_x);
            if response.pressed() {
                if ui.input().pointer_double_clicked {
                    let (start, end) = word_range_at(ui, text, &style, local_x);
                    state.anchor = Some(start);
                    state.cursor = end;
                } else {
                    let shift = ui.input().shift;
                    state.anchor = if shift {
                        state.anchor.or(Some(state.cursor))
                    } else {
                        Some(next)
                    };
                    state.cursor = next;
                }
            } else {
                state.cursor = next;
            }
        }
    }
    if focused && ui.input().key_enter && !multiline {
        ui.request_focus("");
    }
    ui.set_text_state(id.clone(), state);
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::TextEdit,
        label: None,
        enabled: true,
        selected: None,
    });
    response
}

fn selection(state: &TextState) -> Option<(usize, usize)> {
    state
        .anchor
        .filter(|anchor| *anchor != state.cursor)
        .map(|anchor| (anchor.min(state.cursor), anchor.max(state.cursor)))
}

fn char_to_byte(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

fn word_range_at(ui: &UiBuilder, text: &str, style: &UiTextStyle, x: f32) -> (usize, usize) {
    let chars = text.chars().collect::<Vec<_>>();
    let cursor = cursor_at_x(ui, text, style, x).min(chars.len());
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut start = cursor;
    let mut end = cursor;
    while start > 0 && is_word(chars[start - 1]) {
        start -= 1;
    }
    while end < chars.len() && is_word(chars[end]) {
        end += 1;
    }
    if start == end {
        (cursor, cursor)
    } else {
        (start, end)
    }
}

fn cursor_at_x(ui: &UiBuilder, text: &str, style: &UiTextStyle, x: f32) -> usize {
    let mut best = 0;
    let mut best_distance = f32::INFINITY;
    for (index, byte) in text
        .char_indices()
        .map(|(byte, _)| byte)
        .chain(std::iter::once(text.len()))
        .enumerate()
    {
        let width = ui.measure_text(&text[..byte], style, f32::INFINITY).x;
        let distance = (width - x).abs();
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    best
}

fn delete_selection(text: &mut String, state: &mut TextState) -> bool {
    let Some((start, end)) = selection(state) else {
        return false;
    };
    let bytes = char_to_byte(text, start)..char_to_byte(text, end);
    text.replace_range(bytes, "");
    state.cursor = start;
    state.anchor = None;
    true
}

fn insert_text(text: &mut String, state: &mut TextState, insert: &str) {
    delete_selection(text, state);
    let byte = char_to_byte(text, state.cursor);
    text.insert_str(byte, insert);
    state.cursor += insert.chars().count();
    state.anchor = None;
}

fn edit_text(ui: &mut UiBuilder, text: &mut String, state: &mut TextState, multiline: bool) {
    let input = ui.input().clone();
    let char_count = text.chars().count();
    if input.key_select_all {
        state.anchor = Some(0);
        state.cursor = char_count;
    }
    if input.clipboard_copy || input.clipboard_cut {
        if let Some((start, end)) = selection(state) {
            let selected = text[char_to_byte(text, start)..char_to_byte(text, end)].to_owned();
            ui.copy_to_clipboard(selected);
            if input.clipboard_cut {
                delete_selection(text, state);
            }
        }
    }
    if let Some(paste) = &input.clipboard_paste {
        insert_text(text, state, paste);
    }
    if input.key_backspace && !delete_selection(text, state) && state.cursor > 0 {
        let from = char_to_byte(text, state.cursor - 1);
        let to = char_to_byte(text, state.cursor);
        text.replace_range(from..to, "");
        state.cursor -= 1;
    }
    if input.key_delete && !delete_selection(text, state) {
        let char_count = text.chars().count();
        if state.cursor < char_count {
            let from = char_to_byte(text, state.cursor);
            let to = char_to_byte(text, state.cursor + 1);
            text.replace_range(from..to, "");
        }
    }
    if !input.text.is_empty() {
        insert_text(text, state, &input.text);
    }
    if multiline && input.key_enter {
        insert_text(text, state, "\n");
    }
    let char_count = text.chars().count();
    if input.key_left {
        let next = if input.shift {
            state.cursor.saturating_sub(1)
        } else {
            selection(state).map_or_else(|| state.cursor.saturating_sub(1), |(start, _)| start)
        };
        if input.shift {
            state.anchor.get_or_insert(state.cursor);
        } else {
            state.anchor = None;
        }
        state.cursor = next;
    }
    if input.key_right {
        let next = if input.shift {
            (state.cursor + 1).min(char_count)
        } else {
            selection(state).map_or_else(|| (state.cursor + 1).min(char_count), |(_, end)| end)
        };
        if input.shift {
            state.anchor.get_or_insert(state.cursor);
        } else {
            state.anchor = None;
        }
        state.cursor = next;
    }
    if input.key_home {
        if input.shift {
            state.anchor.get_or_insert(state.cursor);
        } else {
            state.anchor = None;
        }
        state.cursor = 0;
    }
    if input.key_end {
        if input.shift {
            state.anchor.get_or_insert(state.cursor);
        } else {
            state.anchor = None;
        }
        state.cursor = char_count;
    }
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
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let text_style = label_style(ui);
    let selected = options.get(*value).copied().unwrap_or_default();
    let text_width = ui.measure_text(selected, &text_style, f32::INFINITY).x;
    let padding = style.spacing.button_padding;
    let size = vec2(
        (text_width + padding.x * 2.0 + 18.0).max(96.0),
        style.spacing.interact_size.y,
    );
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let response = ui.add_with_response(
        {
            let mut ui = ui.stack(Padding::ZERO);
            let frame = Rect::from_min_size(Pos2::ZERO, size).expand(visuals.expansion);
            ui.paint_rect(
                frame,
                Some(egui_color(visuals.weak_bg_fill)),
                Some((egui_color(visuals.bg_stroke.color), visuals.bg_stroke.width)),
                f32::from(visuals.corner_radius.nw),
            );
            // egui centers the ComboBox label in the full button height.
            // A child column with egui's button padding would shift it down.
            let mut label = ui.column(0.0, Padding::symmetric(padding.x, 0.0));
            label.label_left_centered(
                selected,
                text_style.clone(),
                vec2((size.x - padding.x * 2.0 - 16.0).max(1.0), size.y),
            );
            ui.add(label);
            let arrow = vec![
                Pos2::new(size.x - 20.0, size.y * 0.5 - 3.0),
                Pos2::new(size.x - 10.0, size.y * 0.5 - 3.0),
                Pos2::new(size.x - 15.0, size.y * 0.5 + 3.0),
            ];
            ui.paint_polygon(arrow, egui_color(visuals.fg_stroke.color), size);
            ui.set_min_size(size);
            ui
        },
        id.clone(),
    );
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        if ui.input().key_escape {
            *open = false;
        }
        let list_rect = Rect::from_min_size(
            Pos2::new(response.rect.left(), response.rect.bottom() + 4.0),
            vec2(
                response.rect.width().max(100.0),
                (options.len() as f32) * 24.0 + 8.0,
            ),
        );
        let (fill, stroke, corner) = menu_frame(ui);
        let mut list = ui.child_at(list_rect);
        list.paint_rect(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            Some(fill),
            stroke,
            corner,
        );
        let selection_fill = egui_color(style.visuals.selection.bg_fill);
        let row_width = (list_rect.width() - 8.0).max(24.0);
        for (index, option) in options.iter().enumerate() {
            let mut row = list.stack(Padding::symmetric(6.0, 2.0));
            let row_size = vec2(row_width, 20.0);
            let row_rect = Rect::from_min_size(list.next_widget_position(), row_size);
            let hovered = list
                .input()
                .pointer_pos
                .is_some_and(|pointer| row_rect.contains(pointer));
            if hovered || index == *value {
                row.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, row_size),
                    selection_fill,
                    3.0,
                );
            }
            row.label_left_centered(*option, text_style.clone(), row_size);
            row.set_min_size(row_size);
            if list
                .add_with_response(row, format!("{id}.option.{index}"))
                .pressed()
            {
                *value = index;
                *open = false;
            }
        }
        ui.overlay(list, list_rect);
        dismiss_on_outside_click(ui, open, response.rect, list_rect);
    }
    response
}
pub fn select_sized(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
    width: f32,
) -> Response {
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let selected = options.get(*value).copied().unwrap_or_default();
    let padding = style.spacing.button_padding;
    let size = vec2(width, style.spacing.interact_size.y);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let mut text_style = ui.style().button.clone();
    text_style.color = egui_color(visuals.text_color());
    let response = ui.add_with_response(
        {
            let mut ui = ui.stack(Padding::ZERO);
            let frame = Rect::from_min_size(Pos2::ZERO, size).expand(visuals.expansion);
            ui.paint_rect(
                frame,
                Some(egui_color(visuals.weak_bg_fill)),
                Some((egui_color(visuals.bg_stroke.color), visuals.bg_stroke.width)),
                f32::from(visuals.corner_radius.nw),
            );
            // egui centers the ComboBox label in the full button height.
            let mut label = ui.column(0.0, Padding::symmetric(padding.x, 0.0));
            label.label_left_centered(
                selected,
                text_style.clone(),
                vec2((size.x - padding.x * 2.0 - 16.0).max(1.0), size.y),
            );
            ui.add(label);
            let arrow = vec![
                Pos2::new(size.x - 19.84, size.y * 0.5 - 3.1),
                Pos2::new(size.x - 10.16, size.y * 0.5 - 3.1),
                Pos2::new(size.x - 15.0, size.y * 0.5 + 3.17),
            ];
            ui.paint_polygon(arrow, egui_color(visuals.fg_stroke.color), size);
            ui.set_min_size(size);
            ui
        },
        id.clone(),
    );
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        if ui.input().key_escape {
            *open = false;
        }
        let list_rect = Rect::from_min_size(
            Pos2::new(response.rect.left(), response.rect.bottom() + 4.0),
            vec2(
                response.rect.width().max(100.0),
                (options.len() as f32) * 24.0 + 8.0,
            ),
        );
        let (fill, stroke, corner) = menu_frame(ui);
        let mut list = ui.child_at(list_rect);
        list.paint_rect(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            Some(fill),
            stroke,
            corner,
        );
        let selection_fill = egui_color(style.visuals.selection.bg_fill);
        let row_width = (list_rect.width() - 8.0).max(24.0);
        for (index, option) in options.iter().enumerate() {
            let mut row = list.stack(Padding::symmetric(6.0, 2.0));
            let row_size = vec2(row_width, 20.0);
            let row_rect = Rect::from_min_size(list.next_widget_position(), row_size);
            let hovered = list
                .input()
                .pointer_pos
                .is_some_and(|pointer| row_rect.contains(pointer));
            if hovered || index == *value {
                row.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, row_size),
                    selection_fill,
                    3.0,
                );
            }
            row.label_left_centered(*option, text_style.clone(), row_size);
            row.set_min_size(row_size);
            if list
                .add_with_response(row, format!("{id}.option.{index}"))
                .pressed()
            {
                *value = index;
                *open = false;
            }
        }
        ui.overlay(list, list_rect);
        dismiss_on_outside_click(ui, open, response.rect, list_rect);
    }
    response
}

/// Draws a labelled combo box with a closed button and option list.
pub fn combo_box_labeled(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    let response;
    ui.add({
        let mut ui = ui.row(6.0, Padding::ZERO);
        response = combo_box(&mut ui, id, value, open, options);
        ui.label(label);
        ui
    });
    response
}

/// Draws a vertically scrolling viewport whose offset the caller persists.
pub fn scroll_area(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    offset: &mut Vec2,
    max_height: f32,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let id = id.into();
    let width = ui.available_size().x;
    let scroll_origin = ui.next_widget_position();
    let viewport_guess = Rect::from_min_size(scroll_origin, vec2(width, max_height));
    let known_max = ui
        .input()
        .scroll_metrics
        .get(&id)
        .map_or(0.0, |height| (height - max_height).max(0.0));
    let mut requested_offset = *offset;
    if let Some((target, _align)) = ui.take_scroll_request() {
        if target.bottom() > viewport_guess.bottom() {
            requested_offset.y += target.bottom() - viewport_guess.bottom();
        } else if target.top() < viewport_guess.top() {
            requested_offset.y += target.top() - viewport_guess.top();
        }
        if target.right() > viewport_guess.right() {
            requested_offset.x += target.right() - viewport_guess.right();
        } else if target.left() < viewport_guess.left() {
            requested_offset.x += target.left() - viewport_guess.left();
        }
    }
    requested_offset += ui.take_scroll_delta();
    if ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| viewport_guess.contains(pointer))
    {
        requested_offset.y -= ui.input().scroll_delta.y;
    }
    if known_max > 0.0 {
        requested_offset.y = requested_offset.y.clamp(0.0, known_max);
    }
    let build_offset = requested_offset;
    let mut content = ui.column(4.0, Padding::ZERO);
    let content_origin = content.layout_origin();
    content.translate_layout(scroll_origin - content_origin - build_offset);
    build(&mut content);
    let content_height = content.size().y;
    ui.input_mut()
        .scroll_metrics
        .insert(id.clone(), content_height);
    let max_offset = (content_height - max_height).max(0.0);
    let drawn_offset = build_offset.y.clamp(0.0, max_offset);
    let response = ui.add_vertical_scroll_area(
        content,
        id.clone(),
        Vec2::new(build_offset.x, drawn_offset),
        Some(vec2(width, max_height)),
    );
    offset.y = drawn_offset;
    if max_offset > 0.0 {
        let visuals = widget_visuals(ui, &id, response.rect);
        let corner = f32::from(visuals.corner_radius.nw);
        let viewport = response.rect;
        let track = Rect::from_min_size(
            Pos2::new(viewport.right() - 8.0, viewport.top()),
            vec2(8.0, viewport.height()),
        );
        let mut rail = ui.child_at(track);
        rail.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, track.size()),
            egui_color(visuals.bg_fill),
            corner,
        );
        ui.overlay(rail, track);
        let thumb_height =
            (viewport.height() * viewport.height() / content_height).clamp(24.0, viewport.height());
        let travel = (viewport.height() - thumb_height).max(0.0);
        let thumb_y = track.top() + travel * (drawn_offset / max_offset);
        let thumb = Rect::from_min_size(
            Pos2::new(track.left() + 1.0, thumb_y),
            vec2(6.0, thumb_height),
        );
        let mut thumb_ui = ui.child_at(thumb);
        thumb_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, thumb.size()),
            egui_color(visuals.fg_stroke.color),
            corner,
        );
        let thumb_response = ui.overlay_with_response(thumb_ui, thumb, format!("{id}.thumb"));
        if (thumb_response.pressed() || thumb_response.dragged())
            && let Some(pointer) = ui.input().pointer_pos
            && travel > 0.0
        {
            let t = ((pointer.y - track.top() - thumb_height * 0.5) / travel).clamp(0.0, 1.0);
            offset.y = t * max_offset;
        }
    }
    response
}

/// Draws a grouped frame around builder content.
pub fn group(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let style = ui.style().egui_style();
    let stroke = style.visuals.widgets.noninteractive.bg_stroke;
    let corner = f32::from(style.visuals.widgets.noninteractive.corner_radius.nw);
    let mut content = ui.column(4.0, Padding::same(7.0));
    build(&mut content);
    let response = ui.add_with_response(content, id);
    let rect = response.rect;
    ui.paint_rect_at(
        rect.min,
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        None,
        Some((egui_color(stroke.color), stroke.width)),
        corner,
    );
    response
}

fn dismiss_on_outside_click(ui: &UiBuilder, open: &mut bool, anchor: Rect, panel: Rect) {
    if *open
        && ui.input().pointer_pressed
        && ui
            .input()
            .pointer_pos
            .is_some_and(|pointer| !panel.contains(pointer) && !anchor.contains(pointer))
    {
        *open = false;
    }
}

/// Draws a button that opens a content menu below itself.
///
/// The caller owns `open` so the menu survives frames.
pub fn menu_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    open: &mut bool,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let id = id.into();
    let response = ui.button_with_id(id, label);
    if response.pressed() {
        *open = !*open;
    }
    show_menu_popup(ui, &response, label, open, build);
    response
}

fn show_menu_popup(
    ui: &mut UiBuilder,
    response: &Response,
    label: &str,
    open: &mut bool,
    build: impl FnOnce(&mut UiBuilder),
) {
    if !*open {
        return;
    }
    let label_width = if label.is_empty() {
        0.0
    } else {
        ui.measure_text(label, &label_style(ui), f32::INFINITY).x + 24.0
    };
    let width = response.rect.width().max(label_width).max(120.0);
    let mut list_rect = Rect::from_min_size(
        Pos2::new(response.rect.left(), response.rect.bottom() + 4.0),
        vec2(width, 24.0),
    );
    let mut list = ui.child_at(list_rect);
    let mut content = list.column(2.0, Padding::same(4.0));
    build(&mut content);
    let height = content.size().y.max(12.0);
    list_rect.set_height(height);
    list.set_min_size(list_rect.size());
    let (fill, stroke, corner) = menu_frame(ui);
    list.paint_rect(
        Rect::from_min_size(Pos2::ZERO, list_rect.size()),
        Some(fill),
        stroke,
        corner,
    );
    list.add(content);
    ui.overlay(list, list_rect);
    if ui.input().key_escape {
        *open = false;
    }
    dismiss_on_outside_click(ui, open, response.rect, list_rect);
}

/// Draws an image button that opens a content menu below itself.
pub fn menu_image_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    texture: &str,
    size: Vec2,
    open: &mut bool,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let id = id.into();
    let response = image_button(ui, id, texture, size);
    if response.pressed() {
        *open = !*open;
    }
    show_menu_popup(ui, &response, "", open, build);
    response
}

/// Draws an image-and-text button that opens a content menu below itself.
pub fn menu_image_text_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    texture: &str,
    text: &str,
    size: Vec2,
    open: &mut bool,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let id = id.into();
    let response = ui.add_with_response(
        {
            let mut ui = ui.row(4.0, Padding::ZERO);
            ui.add({
                let mut ui = ui.stack(Padding::ZERO);
                let size = size.max(vec2(18.0, 18.0));
                ui.paint_image(
                    Rect::from_min_size(Pos2::ZERO, size),
                    texture,
                    UiColor::WHITE,
                );
                ui.set_min_size(size);
                ui
            });
            ui.label_with_style(text, label_style(&ui));
            ui
        },
        id,
    );
    if response.pressed() {
        *open = !*open;
    }
    show_menu_popup(ui, &response, text, open, build);
    response
}

/// Draws a textured image inside a button frame.
pub fn image_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    texture: &str,
    size: Vec2,
) -> Response {
    let id = id.into();
    let size = size.max(vec2(24.0, 24.0));
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect(
        Rect::from_min_size(Pos2::ZERO, size),
        Some(egui_color(visuals.weak_bg_fill)),
        Some((egui_color(visuals.bg_stroke.color), visuals.bg_stroke.width)),
        f32::from(visuals.corner_radius.nw),
    );
    stack.paint_image(
        Rect::from_min_size(Pos2::new(2.0, 2.0), size - vec2(4.0, 4.0)),
        texture,
        UiColor::WHITE,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id);
    if response.hovered() {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    response
}

/// Draws a color swatch that opens RGBA sliders below itself.
pub fn color_edit_button(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    color: &mut UiColor,
    open: &mut bool,
) -> Response {
    let id = id.into();
    let size = vec2(24.0, 24.0);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let corner = f32::from(visuals.corner_radius.nw);
    let mut swatch = ui.stack(Padding::ZERO);
    let rect = Rect::from_min_size(Pos2::ZERO, size);
    swatch.paint_rect(
        rect,
        Some(*color),
        Some((egui_color(visuals.bg_stroke.color), visuals.bg_stroke.width)),
        corner,
    );
    swatch.set_min_size(size);
    let response = ui.add_with_response(swatch, id.clone());
    paint_hover_background(ui, &response, &visuals, corner);
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        let (fill, stroke, menu_corner) = menu_frame(ui);
        let panel_rect = Rect::from_min_size(
            Pos2::new(response.rect.left(), response.rect.bottom() + 4.0),
            vec2(150.0, 112.0),
        );
        let mut panel = ui.child_at(panel_rect);
        panel.paint_rect(
            Rect::from_min_size(Pos2::ZERO, panel_rect.size()),
            Some(fill),
            stroke,
            menu_corner,
        );
        let mut content = panel.column(4.0, Padding::same(6.0));
        let mut channels = [color.r, color.g, color.b, color.a];
        for (index, channel) in channels.iter_mut().enumerate() {
            let mut value = f32::from(*channel);
            content.add({
                let mut ui = content.row_centered(6.0, Padding::ZERO);
                ui.label(["R", "G", "B", "A"][index]);
                slider(
                    &mut ui,
                    format!("{id}.channel.{index}"),
                    &mut value,
                    0.0,
                    255.0,
                    96.0,
                );
                ui
            });
            *channel = value.round().clamp(0.0, 255.0) as u8;
        }
        *color = UiColor::rgba(channels[0], channels[1], channels[2], channels[3]);
        panel.add(content);
        panel.set_min_size(panel_rect.size());
        ui.overlay(panel, panel_rect);
        if ui.input().key_escape {
            *open = false;
        }
        dismiss_on_outside_click(ui, open, response.rect, panel_rect);
    }
    response
}

/// Draws an interactive resize handle that only reports drags.
pub fn resize_handle(ui: &mut UiBuilder, id: impl Into<String>, size: Vec2) -> Response {
    resize_handle_axis(ui, id, size, size.y > size.x)
}

/// Draws a resize handle with an explicit drag axis.
pub fn resize_handle_axis(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    size: Vec2,
    vertical: bool,
) -> Response {
    let response = ui.interact(id, size);
    if response.hovered() || response.dragged() {
        ui.set_cursor_icon(if vertical {
            crate::UiCursor::ResizeVertical
        } else {
            crate::UiCursor::ResizeHorizontal
        });
    }
    response
}

/// Draws a hyperlink-styled label.
pub fn hyperlink(ui: &mut UiBuilder, id: impl Into<String>, text: &str) -> Response {
    let style = UiTextStyle {
        color: egui_color(ui.style().egui_style.visuals.hyperlink_color),
        ..label_style(ui)
    };
    let mut stack = ui.stack(Padding::ZERO);
    stack.label_with_style(text, style);
    ui.add_with_response(stack, id)
}

/// Draws an egui-style combo box using an externally owned open state.
pub fn combo_box(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    select(ui, id, value, open, options)
}

/// Draws an expandable section header.
pub fn combo_box_sized(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
    width: f32,
) -> Response {
    select_sized(ui, id, value, open, options, width)
}

pub fn collapsing_header(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    label: &str,
    open: &mut bool,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let icon_width = ui.style().egui_style.spacing.icon_width;
    let indent = ui.style().egui_style.spacing.indent;
    let response = ui.add_with_response(
        {
            let mut ui = ui.row_centered_visual(icon_width, Padding::same(4.0));
            ui.label_with_style(if *open { "v" } else { ">" }, label_style(&ui));
            ui.label_with_style(label, label_style(&ui));
            ui
        },
        id,
    );
    let visuals = widget_visuals(ui, response.id(), response.rect);
    paint_hover_background(ui, &response, &visuals, f32::from(visuals.corner_radius.nw));
    if response.clicked() {
        *open = !*open;
    }
    if *open {
        ui.add({
            let mut ui = ui.column(4.0, Padding::symmetric(indent, 4.0));
            build(&mut ui);
            ui
        });
    }
    response
}

/// Adds a tooltip overlay when `response` is hovered.
pub fn tooltip(ui: &mut UiBuilder, response: &Response, text: &str) {
    if !response.hovered() {
        return;
    }
    let style = label_style(ui);
    let measured = ui.measure_text(text, &style, f32::INFINITY);
    let padding = 6.0;
    let pos = ui
        .input()
        .pointer_pos
        .map_or(response.rect.center(), |pointer| pointer + vec2(12.0, 12.0));
    let rect = Rect::from_min_size(pos, measured + vec2(padding * 2.0, 8.0));
    let mut tip = ui.child_at(rect);
    let (fill, stroke, corner) = menu_frame(ui);
    tip.paint_rect(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        Some(fill),
        stroke,
        corner,
    );
    let mut content = tip.column(0.0, Padding::symmetric(padding, 4.0));
    content.label_with_style(text, style);
    tip.add(content);
    tip.set_min_size(rect.size());
    ui.overlay_with_layer(tip, rect, UiLayer::Tooltip);
}

/// Places content at an explicit rectangle, like an egui area.
pub fn area(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: Rect,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let mut area = ui.child_at(rect);
    let mut content = area.column(4.0, Padding::ZERO);
    build(&mut content);
    area.add(content);
    area.set_min_size(rect.size());
    ui.overlay_with_response(area, rect, id)
}

/// Draws a filled panel over `rect` with inner padding.
pub fn panel(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: Rect,
    padding: Padding,
    fill: UiColor,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let mut panel = ui.child_at(rect);
    panel.paint_rect(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        Some(fill),
        None,
        0.0,
    );
    let mut content = panel.column(4.0, padding);
    build(&mut content);
    panel.add(content);
    panel.set_min_size(rect.size());
    ui.overlay_with_response(panel, rect, id)
}

/// Draws a panel that fills the left side of `screen`.
pub fn side_panel(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    width: f32,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let visuals = ui.style().egui_style.visuals.clone();
    let margin = ui.style().egui_style.spacing.window_margin;
    let rect = Rect::from_min_size(screen.min, vec2(width, screen.height()));
    panel(
        ui,
        id,
        rect,
        Padding::new(
            f32::from(margin.left),
            f32::from(margin.right),
            f32::from(margin.top),
            f32::from(margin.bottom),
        ),
        egui_color(visuals.panel_fill),
        build,
    )
}

/// Draws a panel that fills the top side of `screen`.
pub fn top_panel(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    height: f32,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let visuals = ui.style().egui_style.visuals.clone();
    let margin = ui.style().egui_style.spacing.window_margin;
    let rect = Rect::from_min_size(screen.min, vec2(screen.width(), height));
    panel(
        ui,
        id,
        rect,
        Padding::new(
            f32::from(margin.left),
            f32::from(margin.right),
            f32::from(margin.top),
            f32::from(margin.bottom),
        ),
        egui_color(visuals.panel_fill),
        build,
    )
}

/// Draws a panel that fills the remaining screen area.
pub fn central_panel(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    let visuals = ui.style().egui_style.visuals.clone();
    let margin = ui.style().egui_style.spacing.window_margin;
    panel(
        ui,
        id,
        screen,
        Padding::new(
            f32::from(margin.left),
            f32::from(margin.right),
            f32::from(margin.top),
            f32::from(margin.bottom),
        ),
        egui_color(visuals.panel_fill),
        build,
    )
}

/// Draws a popup panel anchored below `anchor` when `open` is set.
pub fn popup(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    anchor: Rect,
    open: &mut bool,
    width: f32,
    build: impl FnOnce(&mut UiBuilder),
) -> Response {
    if !*open {
        return ui.interact(id, Vec2::ZERO);
    }
    let mut panel = ui.child_at(Rect::from_min_size(
        Pos2::new(anchor.left(), anchor.bottom() + 4.0),
        vec2(width, 24.0),
    ));
    let mut content = panel.column(4.0, Padding::same(6.0));
    build(&mut content);
    let height = content.size().y.max(12.0);
    let rect = Rect::from_min_size(
        Pos2::new(anchor.left(), anchor.bottom() + 4.0),
        vec2(width, height),
    );
    let (fill, stroke, corner) = menu_frame(ui);
    panel.paint_rect(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        Some(fill),
        stroke,
        corner,
    );
    panel.add(content);
    panel.set_min_size(rect.size());
    let response = ui.overlay_with_response(panel, rect, id);
    if ui.input().key_escape {
        *open = false;
    }
    dismiss_on_outside_click(ui, open, anchor, rect);
    response
}

/// Draws a dimmed modal layer with a centered window.
pub fn modal(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    size: Vec2,
    title: &str,
    build: impl FnOnce(&mut UiBuilder),
) {
    ui.paint_rect_at(
        screen.min,
        Rect::from_min_size(Pos2::ZERO, screen.size()),
        Some(UiColor::rgba(0, 0, 0, 150)),
        None,
        0.0,
    );
    let mut window_rect = Rect::from_center_size(screen.center(), size);
    window(ui, id, &mut window_rect, title, build);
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
    let id = id.into();
    let size = vec2(10.0, height);
    let visuals = widget_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let corner = f32::from(visuals.corner_radius.nw);
    let mut stack = ui.stack(Padding::ZERO);
    let track = Rect::from_min_size(Pos2::ZERO, size);
    stack.paint_rect_filled(track, egui_color(visuals.bg_fill), corner);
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
        egui_color(visuals.fg_stroke.color),
        corner,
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
///
/// Returns `true` when the built-in close button was pressed this frame.
pub fn window(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut UiBuilder),
) -> bool {
    window_impl(ui, id, rect, title, build)
}

/// Draws a window with a title-bar close action.
///
/// Returns `true` when the close button was pressed this frame.
pub fn window_with_close(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut UiBuilder),
) -> bool {
    window(ui, id, rect, title, build)
}

fn window_impl(
    ui: &mut UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut UiBuilder),
) -> bool {
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let visuals = &style.visuals;
    let panel_fill = egui_color(visuals.panel_fill);
    let panel_stroke = (
        egui_color(visuals.window_stroke.color),
        visuals.window_stroke.width,
    );
    let corner = f32::from(visuals.window_corner_radius.nw);
    let line_color = egui_color(visuals.widgets.noninteractive.bg_stroke.color);
    let text_color = egui_color(visuals.widgets.inactive.text_color());
    ui.record_widget_info(WidgetInfo {
        id: id.clone(),
        widget_type: WidgetType::Window,
        label: Some(title.to_owned()),
        enabled: true,
        selected: None,
    });
    let collapsed = ui
        .input()
        .window_states
        .get(&id)
        .is_some_and(|state| state.collapsed);
    let origin = rect.min;
    let size = rect.size();
    let title_height_guess = ui.style().body.font.size + 9.0;
    let visual_size = if collapsed {
        vec2(size.x, title_height_guess + 2.0)
    } else {
        size
    };
    let mut panel = ui.child_at(*rect);
    let background = Rect::from_min_size(Pos2::ZERO, visual_size);
    panel.paint_rect(background, Some(panel_fill), Some(panel_stroke), corner);
    let mut layout = panel.column(4.0, Padding::ZERO);
    let mut title_row = layout.row_centered_visual(6.0, Padding::symmetric(8.0, 4.0));
    let mut title_style = label_style(&title_row);
    title_style.font.size = (title_style.font.size + 4.0).max(14.0);
    title_style.color = text_color;
    title_row.label_with_style(title, title_style);
    let response = layout.add_with_response(title_row, format!("{id}.title"));
    if response.dragged() {
        *rect = rect.translate(response.drag_delta());
    }
    let title_height = response.rect.height();
    let button_y = origin.y + ((title_height - 18.0) * 0.5).max(2.0);
    let close_rect = Rect::from_min_size(
        Pos2::new(origin.x + size.x - 26.0, button_y),
        vec2(18.0, 18.0),
    );
    let collapse_rect = Rect::from_min_size(
        Pos2::new(origin.x + size.x - 48.0, button_y),
        vec2(18.0, 18.0),
    );
    let mut collapsed_now = collapsed;
    let mut collapse = panel.child_at(collapse_rect);
    collapse.paint_rect(
        Rect::from_min_size(Pos2::ZERO, collapse_rect.size()),
        Some(panel_fill),
        Some((
            egui_color(visuals.widgets.noninteractive.bg_stroke.color),
            visuals.widgets.noninteractive.bg_stroke.width,
        )),
        f32::from(visuals.widgets.noninteractive.corner_radius.nw),
    );
    collapse.label_centered(
        if collapsed { "+" } else { "-" },
        UiTextStyle {
            font: UiFont::monospace(12.0),
            color: text_color,
        },
        collapse_rect.size(),
    );
    collapse.set_min_size(collapse_rect.size());
    if panel
        .overlay_with_response(collapse, collapse_rect, format!("{id}.collapse"))
        .pressed()
    {
        collapsed_now = !collapsed;
        if let Some(state) = ui.input_mut().window_states.get_mut(&id) {
            state.collapsed = collapsed_now;
        }
    }
    let mut closed = false;
    let mut close = panel.child_at(close_rect);
    close.paint_rect(
        Rect::from_min_size(Pos2::ZERO, close_rect.size()),
        Some(panel_fill),
        Some((
            egui_color(visuals.widgets.noninteractive.bg_stroke.color),
            visuals.widgets.noninteractive.bg_stroke.width,
        )),
        f32::from(visuals.widgets.noninteractive.corner_radius.nw),
    );
    close.label_centered(
        "×",
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: text_color,
        },
        close_rect.size(),
    );
    close.set_min_size(close_rect.size());
    if panel
        .overlay_with_response(close, close_rect, format!("{id}.close"))
        .pressed()
    {
        closed = true;
    }
    let header = Rect::from_min_size(
        Pos2::new(1.0, 1.0),
        vec2((size.x - 2.0).max(0.0), title_height),
    );
    panel.paint_rect_at(origin, header, Some(panel_fill), None, corner);
    // Square off the bottom corners so the header reads as a title bar.
    let header_base =
        Rect::from_min_size(Pos2::new(0.0, 1.0 + title_height - 5.0), vec2(size.x, 5.0));
    panel.paint_rect_at(origin, header_base, Some(panel_fill), None, 0.0);
    panel.paint_shape_at(
        origin,
        crate::ui_layout::UiShape::Line {
            points: vec![
                Pos2::new(1.0, 1.0 + title_height),
                Pos2::new(size.x - 1.0, 1.0 + title_height),
            ],
            color: line_color,
            width: 1.0,
        },
        vec2(size.x, 1.0),
    );
    if collapsed_now {
        panel.add(layout);
    } else {
        let mut content = layout.column(4.0, Padding::symmetric(8.0, 4.0));
        build(&mut content);
        layout.add(content);
        panel.add(layout);
        let handle_size = vec2(14.0, 14.0);
        let handle_rect = Rect::from_min_size(
            Pos2::new(
                (size.x - handle_size.x).max(0.0),
                (size.y - handle_size.y).max(0.0),
            ),
            handle_size,
        );
        let mut handle = panel.child_at(handle_rect);
        handle.paint_line(
            vec![Pos2::new(4.0, 13.0), Pos2::new(13.0, 4.0)],
            line_color,
            1.5,
            handle_size,
        );
        handle.paint_line(
            vec![Pos2::new(8.0, 13.0), Pos2::new(13.0, 8.0)],
            line_color,
            1.5,
            handle_size,
        );
        handle.set_min_size(handle_size);
        let resize = panel.overlay_with_response(handle, handle_rect, format!("{id}.resize"));
        if resize.dragged() {
            *rect = Rect::from_min_size(
                rect.min,
                (rect.size() + resize.drag_delta()).max(vec2(240.0, 150.0)),
            );
        }
    }
    panel.set_min_size(visual_size);
    let window_rect = Rect::from_min_size(rect.min, if collapsed_now { visual_size } else { size });
    ui.overlay_with_layer(panel, window_rect, UiLayer::Window);
    closed
}

impl UiBuilder {
    /// Adds a section heading using the inherited heading style.
    pub fn heading(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style().heading.clone());
    }

    /// Adds small secondary text.
    pub fn small(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style().small.clone());
    }

    /// Adds emphasized body text.
    pub fn strong(&mut self, text: impl Into<String>) {
        let mut style = self.style().body.clone();
        style.font.size += 1.0;
        self.label_with_style(text, style);
    }

    /// Adds de-emphasized body text.
    pub fn weak(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style().small.clone());
    }

    /// Adds monospace code text.
    pub fn code(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style().monospace.clone());
    }

    /// Adds monospace text.
    pub fn monospace(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style().monospace.clone());
    }

    /// Adds a label with an explicit color.
    pub fn colored_label(&mut self, color: UiColor, text: impl Into<String>) {
        let mut style = self.style().body.clone();
        style.color = color;
        self.label_with_style(text, style);
    }

    /// Adds a hyperlink-styled label.
    pub fn hyperlink(&mut self, id: impl Into<String>, text: &str) -> Response {
        crate::widgets::hyperlink(self, id, text)
    }

    /// Adds a hyperlink that uses its text as the id.
    pub fn link(&mut self, text: impl Into<String>) -> Response {
        let text = text.into();
        crate::widgets::hyperlink(self, text.clone(), &text)
    }

    /// Adds a small button.
    pub fn small_button(&mut self, text: impl Into<String>) -> Response {
        let mut style = self.style().button.clone();
        style.font.size = (style.font.size - 2.0).max(8.0);
        let text = text.into();
        let enabled = self.style().enabled;
        self.button_with_style(text.clone(), text, style, enabled)
    }

    /// Adds a checkbox.
    pub fn checkbox(&mut self, id: impl Into<String>, label: &str, checked: &mut bool) -> Response {
        crate::widgets::checkbox(self, id, label, checked)
    }

    /// Adds a radio button.
    pub fn radio_button(&mut self, id: impl Into<String>, label: &str, checked: bool) -> Response {
        crate::widgets::radio_button(self, id, label, checked)
    }

    /// Adds a selectable label.
    pub fn selectable_label(
        &mut self,
        id: impl Into<String>,
        text: &str,
        selected: bool,
    ) -> Response {
        crate::widgets::selectable_label(self, id, text, selected)
    }

    /// Adds a radio value that writes `value` into `current` when clicked.
    pub fn radio_value<T: PartialEq + Clone>(
        &mut self,
        id: impl Into<String>,
        current: &mut T,
        value: T,
        text: &str,
    ) -> Response {
        let selected = *current == value;
        let mut response = crate::widgets::radio_button(self, id, text, selected);
        if response.clicked() {
            *current = value;
            response.changed = true;
        }
        response
    }

    /// Adds a selectable value that writes `value` into `current` when clicked.
    pub fn selectable_value<T: PartialEq + Clone>(
        &mut self,
        id: impl Into<String>,
        current: &mut T,
        value: T,
        text: &str,
    ) -> Response {
        let selected = *current == value;
        let mut response = crate::widgets::selectable_label(self, id, text, selected);
        if response.clicked() {
            *current = value;
            response.changed = true;
        }
        response
    }

    /// Adds a toggle value backed by a switch.
    pub fn toggle_value(
        &mut self,
        id: impl Into<String>,
        label: &str,
        selected: &mut bool,
    ) -> Response {
        let mut response = crate::widgets::switch(self, id, label, selected);
        response.changed = response.pressed();
        response
    }

    /// Adds a horizontal slider.
    pub fn slider(
        &mut self,
        id: impl Into<String>,
        value: &mut f32,
        min: f32,
        max: f32,
        width: f32,
    ) -> Response {
        let mut response = crate::widgets::slider(self, id, value, min, max, width);
        response.changed = response.pressed() || response.dragged() || response.focused;
        response
    }

    /// Adds a bipolar pan slider.
    pub fn pan_slider(&mut self, id: impl Into<String>, value: &mut f32, width: f32) -> Response {
        let mut response = crate::widgets::pan_slider(self, id, value, width);
        response.changed = response.pressed() || response.dragged() || response.focused;
        response
    }

    /// Adds a vertical slider.
    pub fn vertical_slider(
        &mut self,
        id: impl Into<String>,
        value: &mut f32,
        min: f32,
        max: f32,
        height: f32,
    ) -> Response {
        let mut response = crate::widgets::vertical_slider(self, id, value, min, max, height);
        response.changed = response.pressed() || response.dragged() || response.focused;
        response
    }

    /// Adds a fader.
    pub fn fader(
        &mut self,
        id: impl Into<String>,
        value: &mut f32,
        min: f32,
        max: f32,
        height: f32,
    ) -> Response {
        let mut response = crate::widgets::fader(self, id, value, min, max, height);
        response.changed = response.pressed() || response.dragged() || response.focused;
        response
    }

    /// Adds a drag value.
    pub fn drag_value(&mut self, id: impl Into<String>, value: &mut f64, speed: f64) -> Response {
        let mut response = crate::widgets::drag_value(self, id, value, speed);
        response.changed = response.dragged();
        response
    }

    /// Adds a rotary knob.
    pub fn knob(&mut self, id: impl Into<String>, value: &mut f32, min: f32, max: f32) -> Response {
        let mut response = crate::widgets::knob(self, id, value, min, max);
        response.changed = response.pressed() || response.dragged() || response.focused;
        response
    }

    /// Adds a switch.
    pub fn switch(&mut self, id: impl Into<String>, label: &str, on: &mut bool) -> Response {
        let mut response = crate::widgets::switch(self, id, label, on);
        response.changed = response.pressed();
        response
    }

    /// Adds a single-line text field.
    pub fn text_edit_singleline(&mut self, id: impl Into<String>, text: &mut String) -> Response {
        crate::widgets::text_edit(self, id, text)
    }

    /// Adds a multiline text field.
    pub fn text_edit_multiline(&mut self, id: impl Into<String>, text: &mut String) -> Response {
        crate::widgets::text_edit_sized(
            self,
            id,
            text,
            self.style().egui_style.spacing.text_edit_width,
            true,
        )
    }

    /// Adds a text field with an explicit width and multiline mode.
    pub fn text_edit_sized(
        &mut self,
        id: impl Into<String>,
        text: &mut String,
        desired_width: f32,
        multiline: bool,
    ) -> Response {
        crate::widgets::text_edit_sized(self, id, text, desired_width, multiline)
    }

    /// Adds a text field with hint text.
    pub fn text_edit_hint(
        &mut self,
        id: impl Into<String>,
        text: &mut String,
        hint: &str,
    ) -> Response {
        crate::widgets::text_edit_hint(self, id, text, hint)
    }

    /// Adds a password text field.
    pub fn text_edit_password(&mut self, id: impl Into<String>, text: &mut String) -> Response {
        crate::widgets::text_edit_password(self, id, text)
    }

    /// Adds a text field with a character limit.
    pub fn text_edit_char_limit(
        &mut self,
        id: impl Into<String>,
        text: &mut String,
        limit: usize,
    ) -> Response {
        crate::widgets::text_edit_char_limit(self, id, text, limit)
    }

    /// Adds a progress bar.
    pub fn progress_bar(&mut self, id: impl Into<String>, progress: f32, width: f32) -> Response {
        let mut response = crate::widgets::progress_bar(self, id, progress, width);
        response.changed = response.pressed();
        response
    }

    /// Adds an animated spinner.
    pub fn spinner(&mut self, id: impl Into<String>, size: f32) -> Response {
        crate::widgets::spinner(self, id, size)
    }

    /// Adds a combo box.
    pub fn combo_box(
        &mut self,
        id: impl Into<String>,
        value: &mut usize,
        open: &mut bool,
        options: &[&str],
    ) -> Response {
        let mut response = crate::widgets::combo_box(self, id, value, open, options);
        response.changed = response.pressed();
        response
    }

    /// Adds a colour swatch with RGBA editing.
    pub fn color_edit_button(
        &mut self,
        id: impl Into<String>,
        color: &mut UiColor,
        open: &mut bool,
    ) -> Response {
        let mut response = crate::widgets::color_edit_button(self, id, color, open);
        response.changed = response.pressed();
        response
    }

    /// Adds a textured image button.
    pub fn image_button(&mut self, id: impl Into<String>, texture: &str, size: Vec2) -> Response {
        crate::widgets::image_button(self, id, texture, size)
    }

    /// Adds a resize handle.
    pub fn resize_handle(&mut self, id: impl Into<String>, size: Vec2) -> Response {
        crate::widgets::resize_handle(self, id, size)
    }

    /// Adds a collapsing section.
    pub fn collapsing_header(
        &mut self,
        id: impl Into<String>,
        label: &str,
        open: &mut bool,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        crate::widgets::collapsing_header(self, id, label, open, build)
    }

    /// Adds a menu button whose content is built by `build`.
    pub fn menu_button(
        &mut self,
        id: impl Into<String>,
        label: &str,
        open: &mut bool,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        crate::widgets::menu_button(self, id, label, open, build)
    }

    /// Adds an image button with a content menu.
    pub fn menu_image_button(
        &mut self,
        id: impl Into<String>,
        texture: &str,
        size: Vec2,
        open: &mut bool,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        crate::widgets::menu_image_button(self, id, texture, size, open, build)
    }

    /// Adds an image-and-text button with a content menu.
    pub fn menu_image_text_button(
        &mut self,
        id: impl Into<String>,
        texture: &str,
        text: &str,
        size: Vec2,
        open: &mut bool,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        crate::widgets::menu_image_text_button(self, id, texture, text, size, open, build)
    }

    /// Adds a vertically scrolling area whose offset the caller persists.
    pub fn scroll_area(
        &mut self,
        id: impl Into<String>,
        offset: &mut Vec2,
        max_height: f32,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        crate::widgets::scroll_area(self, id, offset, max_height, build)
    }
}

impl UiBuilder {
    /// Adds a multiline monospace text editor.
    pub fn code_editor(&mut self, id: impl Into<String>, text: &mut String) -> Response {
        crate::widgets::text_edit_sized(self, id, text, 320.0, true)
    }

    /// Adds an RGB colour editor.
    pub fn color_edit_button_rgb(
        &mut self,
        id: impl Into<String>,
        rgb: &mut [f32; 3],
        open: &mut bool,
    ) -> Response {
        let mut color = UiColor::rgb(
            (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        );
        let mut response = crate::widgets::color_edit_button(self, id, &mut color, open);
        *rgb = [
            f32::from(color.r) / 255.0,
            f32::from(color.g) / 255.0,
            f32::from(color.b) / 255.0,
        ];
        response.changed |= response.pressed();
        response
    }

    /// Adds an unmultiplied RGBA colour editor.
    pub fn color_edit_button_rgba_unmultiplied(
        &mut self,
        id: impl Into<String>,
        rgba: &mut [f32; 4],
        open: &mut bool,
    ) -> Response {
        let mut color = UiColor::rgba(
            (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            (rgba[3].clamp(0.0, 1.0) * 255.0).round() as u8,
        );
        let mut response = crate::widgets::color_edit_button(self, id, &mut color, open);
        *rgba = [
            f32::from(color.r) / 255.0,
            f32::from(color.g) / 255.0,
            f32::from(color.b) / 255.0,
            f32::from(color.a) / 255.0,
        ];
        response.changed |= response.pressed();
        response
    }

    /// Adds an unmultiplied sRGBA colour editor.
    pub fn color_edit_button_srgba_unmultiplied(
        &mut self,
        id: impl Into<String>,
        srgba: &mut [u8; 4],
        open: &mut bool,
    ) -> Response {
        let mut color = UiColor::rgba(srgba[0], srgba[1], srgba[2], srgba[3]);
        let mut response = crate::widgets::color_edit_button(self, id, &mut color, open);
        *srgba = [color.r, color.g, color.b, color.a];
        response.changed |= response.pressed();
        response
    }

    /// Adds an sRGBA colour editor.
    pub fn color_edit_button_srgba(
        &mut self,
        id: impl Into<String>,
        color: &mut egui::Color32,
        open: &mut bool,
    ) -> Response {
        let [r, g, b, a] = color.to_srgba_unmultiplied();
        let mut rgba = [r, g, b, a];
        let response = self.color_edit_button_srgba_unmultiplied(id, &mut rgba, open);
        *color = egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
        response
    }

    /// Adds an sRGB colour editor.
    pub fn color_edit_button_srgb(
        &mut self,
        id: impl Into<String>,
        srgb: &mut [u8; 3],
        open: &mut bool,
    ) -> Response {
        let mut rgba = [srgb[0], srgb[1], srgb[2], 255];
        let response = self.color_edit_button_srgba_unmultiplied(id, &mut rgba, open);
        *srgb = [rgba[0], rgba[1], rgba[2]];
        response
    }
}

impl UiBuilder {
    /// Adds a radio button without owning the selected value.
    pub fn radio(&mut self, id: impl Into<String>, text: &str, selected: bool) -> Response {
        self.radio_button(id, text, selected)
    }

    /// Adds a collapsing section.
    pub fn collapsing(
        &mut self,
        id: impl Into<String>,
        label: &str,
        open: &mut bool,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        self.collapsing_header(id, label, open, build)
    }

    /// Adds a hyperlink-styled label for `url`.
    pub fn hyperlink_to(&mut self, label: &str, url: &str) -> Response {
        self.hyperlink(url.to_owned(), label)
    }

    /// Adds a premultiplied RGBA colour editor.
    pub fn color_edit_button_rgba_premultiplied(
        &mut self,
        id: impl Into<String>,
        rgba: &mut [f32; 4],
        open: &mut bool,
    ) -> Response {
        let a = rgba[3].clamp(0.0, 1.0);
        let mut unmultiplied = if a > 0.0 {
            [rgba[0] / a, rgba[1] / a, rgba[2] / a, a]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };
        let response = self.color_edit_button_rgba_unmultiplied(id, &mut unmultiplied, open);
        let alpha = unmultiplied[3].clamp(0.0, 1.0);
        *rgba = [
            unmultiplied[0] * alpha,
            unmultiplied[1] * alpha,
            unmultiplied[2] * alpha,
            alpha,
        ];
        response
    }

    /// Adds a premultiplied sRGBA colour editor.
    pub fn color_edit_button_srgba_premultiplied(
        &mut self,
        id: impl Into<String>,
        srgba: &mut [u8; 4],
        open: &mut bool,
    ) -> Response {
        let mut unmultiplied =
            egui::Color32::from_rgba_premultiplied(srgba[0], srgba[1], srgba[2], srgba[3])
                .to_srgba_unmultiplied();
        let response = self.color_edit_button_srgba_unmultiplied(id, &mut unmultiplied, open);
        let color = egui::Color32::from_rgba_unmultiplied(
            unmultiplied[0],
            unmultiplied[1],
            unmultiplied[2],
            unmultiplied[3],
        );
        *srgba = [color.r(), color.g(), color.b(), color.a()];
        response
    }

    /// Adds an HSVA colour editor.
    pub fn color_edit_button_hsva(
        &mut self,
        id: impl Into<String>,
        hsva: &mut egui::ecolor::Hsva,
        open: &mut bool,
    ) -> Response {
        let mut color = egui::Color32::from(*hsva);
        let response = self.color_edit_button_srgba(id, &mut color, open);
        *hsva = egui::ecolor::Hsva::from(color);
        response
    }
}

impl UiBuilder {
    /// Drags an angle in radians around the widget centre.
    pub fn drag_angle(&mut self, id: impl Into<String>, radians: &mut f32) -> Response {
        let response = self.interact(id, self.style().interact_size);
        if response.dragged()
            && let Some(pos) = self.input().pointer_pos
        {
            let center = response.rect.center();
            let current = pos - center;
            let previous = pos - self.input().pointer_delta - center;
            let delta = current.y.atan2(current.x) - previous.y.atan2(previous.x);
            let delta = (delta + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            *radians += delta;
            self.set_cursor_icon(crate::UiCursor::Grabbing);
        }
        response
    }

    /// Drags an angle in radians in the range `0..TAU`.
    pub fn drag_angle_tau(&mut self, id: impl Into<String>, radians: &mut f32) -> Response {
        let response = self.drag_angle(id, radians);
        *radians = radians.rem_euclid(std::f32::consts::TAU);
        response
    }
}

/// Horizontal scrollbar built from generic `UiBuilder` primitives.
///
/// `start` and `content`/`visible` use the same caller-defined units. Returns a
/// new `start` when the user clicks or drags the bar.
#[allow(clippy::too_many_arguments)]
pub fn horizontal_scrollbar(
    ui: &mut UiBuilder,
    origin: Pos2,
    bar_rect: Rect,
    track_rect: Rect,
    content: f64,
    visible: f64,
    start: f64,
    id: impl Into<String>,
    bar_fill: UiColor,
    track_fill: UiColor,
    thumb_fill: UiColor,
) -> Option<f64> {
    let theme = ui.style().theme;
    let bar_fill = if bar_fill == UiColor::rgb(0, 0, 0) {
        theme.panel_light
    } else {
        bar_fill
    };
    let track_fill = if track_fill == UiColor::rgb(0, 0, 0) {
        theme.grid
    } else {
        track_fill
    };
    let thumb_fill = if thumb_fill == UiColor::rgb(0, 0, 0) {
        theme.text_muted
    } else {
        thumb_fill
    };
    let id = id.into();
    let bar_rect_local = bar_rect.translate(-origin.to_vec2());
    let track_rect_local = track_rect.translate(-origin.to_vec2());
    let mut bar = ui.child_at(bar_rect_local);
    bar.paint_rect_at(
        Pos2::ZERO,
        Rect::from_min_size(Pos2::ZERO, bar_rect_local.size()),
        Some(bar_fill),
        None,
        0.0,
    );
    let content = content.max(visible).max(1.0);
    let start = start.clamp(0.0, (content - visible).max(0.0));
    let thumb_x =
        track_rect.left() - bar_rect.left() + (start / content) as f32 * track_rect.width();
    let thumb_w = ((visible / content) as f32 * track_rect.width())
        .max(24.0)
        .min(track_rect_local.width());
    let thumb_rect = Rect::from_min_size(
        Pos2::new(
            thumb_x.min(track_rect_local.right() - bar_rect_local.left() - thumb_w),
            track_rect_local.top() - bar_rect_local.top(),
        ),
        Vec2::new(thumb_w, track_rect.height()),
    );
    let track_local = Rect::from_min_size(
        Pos2::new(
            track_rect.left() - bar_rect.left(),
            track_rect.top() - bar_rect.top(),
        ),
        track_rect.size(),
    );
    bar.paint_rect_at(Pos2::ZERO, track_local, Some(track_fill), None, 3.0);
    bar.paint_rect_at(Pos2::ZERO, thumb_rect, Some(thumb_fill), None, 3.0);
    bar.set_min_size(bar_rect_local.size());
    let response = ui.add_with_response(bar, id);
    if (response.clicked() || response.dragged())
        && let Some(pos) = ui.input().pointer_pos
    {
        let fraction =
            f64::from(((pos.x - track_rect.left()) / track_rect.width()).clamp(0.0, 1.0));
        return Some(fraction * (content - visible).max(0.0));
    }
    None
}
