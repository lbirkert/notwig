//! Immediate-mode widgets built on [`UiBuilder`](crate::UiBuilder).

use egui::emath::{Pos2, Rect, Vec2, vec2};

use crate::ui_layout::{Padding, UiColor, UiFont, UiLayer, UiNode, UiTextStyle};
use crate::{Response, TextState, Theme, WidgetInfo, WidgetType};

fn paint_hover_background(
    ui: &mut ::teilbar_ui::UiBuilder,
    response: &Response,
    theme: Theme,
    corner: f32,
) {
    if !response.hovered() {
        return;
    }
    ui.set_cursor_icon(crate::UiCursor::PointingHand);
    ui.paint_rect_at(
        response.rect.min,
        Rect::from_min_size(Pos2::ZERO, response.rect.size()),
        Some(UiColor::rgba(
            theme.accent.r,
            theme.accent.g,
            theme.accent.b,
            26,
        )),
        None,
        corner,
    );
}

fn color_from_egui(color: egui::Color32) -> UiColor {
    UiColor::rgba(color.r(), color.g(), color.b(), color.a())
}

fn select_visuals(
    ui: &::teilbar_ui::UiBuilder,
    id: &str,
    rect: Rect,
) -> egui::style::WidgetVisuals {
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| rect.contains(pointer));
    let active =
        (hovered && ui.input().pointer_pressed) || ui.input().active_id.as_deref() == Some(id);
    let focused = ui.input().focus_id.as_deref() == Some(id);
    let clicked = active && hovered && ui.input().pointer_released;
    crate::ui_builder::interaction_visuals(
        ui.style().egui_style(),
        crate::ui_builder::InteractionState {
            enabled: ui.is_enabled(),
            hovered,
            active,
            focused,
            clicked,
        },
    )
}

fn select_label_style(ui: &::teilbar_ui::UiBuilder) -> UiTextStyle {
    let mut style = ui.style().body.clone();
    style.color = color_from_egui(ui.style().egui_style.visuals.widgets.inactive.text_color());
    style
}

fn select_menu_frame(ui: &::teilbar_ui::UiBuilder) -> (UiColor, Option<(UiColor, f32)>, f32) {
    let style = ui.style().egui_style();
    let visuals = &style.visuals;
    (
        color_from_egui(visuals.panel_fill),
        Some((
            color_from_egui(visuals.widgets.noninteractive.bg_stroke.color),
            visuals.widgets.noninteractive.bg_stroke.width,
        )),
        f32::from(visuals.menu_corner_radius.nw),
    )
}

fn label_style(theme: Theme) -> UiTextStyle {
    UiTextStyle {
        font: UiFont::proportional(12.5),
        color: theme.text,
    }
}

/// Draws a checkbox and toggles `checked` when pressed.
pub fn checkbox(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    checked: &mut bool,
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let style = label_style(theme);
    let hover_origin = ui.next_widget_position();
    let hover_width = 16.0 + 2.0 + ui.measure_text(label, &style, f32::INFINITY).x;
    let hovered = ui.input().pointer_pos.is_some_and(|pointer| {
        Rect::from_min_size(hover_origin, vec2(hover_width, 16.0)).contains(pointer)
    });
    let mut row = ui.row_centered_visual(2.0, Padding::ZERO);
    let mut marker = row.stack(Padding::ZERO);
    marker.set_min_size(Vec2::new(14.0, 24.0));
    let box_rect = Rect::from_min_size(Pos2::new(0.0, 5.0), Vec2::splat(14.0)).expand(if hovered {
        1.0
    } else {
        0.0
    });
    marker.paint_rect(
        box_rect,
        Some(if hovered {
            UiColor::rgb(54, 54, 60)
        } else {
            theme.panel_light
        }),
        Some((
            if hovered {
                theme.grid_strong
            } else {
                theme.grid
            },
            1.0,
        )),
        5.0,
    );
    if *checked {
        marker.paint_line(
            vec![
                Pos2::new(3.0, 12.0),
                Pos2::new(7.0, 16.0),
                Pos2::new(11.0, 8.0),
            ],
            theme.text,
            1.0,
            Vec2::new(14.0, 24.0),
        );
    }
    marker.set_min_size(Vec2::splat(16.0));
    row.add(marker);
    row.label_with_style(label, style);
    let response = ui.add_with_response(row, id.clone());
    let response = ui.keyboard_activate(response);
    if hovered {
        ui.set_cursor_icon(crate::UiCursor::PointingHand);
    }
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Checkbox,
        label: Some(label.to_owned()),
        enabled: true,
        selected: Some(*checked),
    });
    if response.pressed() {
        *checked = !*checked;
    }
    response
}

/// Draws a radio button. The caller owns the selected state.
pub fn radio_button(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    checked: bool,
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let style = label_style(theme);
    let hover_origin = ui.next_widget_position();
    let hover_width = 14.0 + 4.0 + ui.measure_text(label, &style, f32::INFINITY).x;
    let hovered = ui.input().pointer_pos.is_some_and(|pointer| {
        Rect::from_min_size(hover_origin, vec2(hover_width, 24.0)).contains(pointer)
    });
    let mut row = ui.row_centered_visual(4.0, Padding::ZERO);
    let mut marker = row.stack(Padding::ZERO);
    marker.set_min_size(vec2(14.0, 24.0));
    marker.paint_circle(
        Pos2::new(7.0, 12.0),
        if hovered { 8.0 } else { 7.0 },
        Some(if hovered {
            UiColor::rgb(54, 54, 60)
        } else {
            theme.panel_light
        }),
        Some((
            if hovered {
                theme.grid_strong
            } else {
                theme.grid
            },
            1.0,
        )),
        vec2(14.0, 24.0),
    );
    if checked {
        marker.paint_circle(
            Pos2::new(7.0, 12.0),
            8.0 / 3.0,
            Some(theme.text),
            None,
            vec2(14.0, 24.0),
        );
    }
    row.add(marker);
    row.label_with_style(label, label_style(theme));
    let response = ui.add_with_response(row, id.clone());
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::RadioButton,
        label: Some(label.to_owned()),
        enabled: true,
        selected: Some(checked),
    });
    ui.keyboard_activate(response)
}

/// Draws a selectable label with the egui selected-state colors.
pub fn selectable_label(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &str,
    selected: bool,
) -> Response {
    ui.button_selectable_with_id(id, text, selected)
}

/// Draws a horizontal progress bar.
pub fn progress_bar(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    progress: f32,
    width: f32,
) -> Response {
    let theme = Theme::default();
    let height = 24.0;
    let progress = progress.clamp(0.0, 1.0);
    let size = vec2(width, height);
    let radius = height * 0.5;
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, size),
        theme.extreme_bg,
        radius,
    );
    let filled = (width * progress).max(radius.min(width));
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, vec2(filled, height)),
        theme.accent_dim,
        radius,
    );
    stack.set_min_size(size);
    ui.add_with_response(stack, id)
}

/// Draws an animated loading spinner.
pub fn spinner(ui: &mut ::teilbar_ui::UiBuilder, id: impl Into<String>, size: f32) -> Response {
    let theme = Theme::default();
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
    stack.paint_line(points, theme.text, 3.0, size);
    stack.set_min_size(size);
    ui.add_with_response(stack, id)
}

/// Draws a switch and toggles `on` when pressed.
pub fn switch(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    on: &mut bool,
) -> Response {
    let theme = Theme::default();
    let mut row = ui.row_centered_visual(2.0, Padding::ZERO);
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    width: f32,
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let size = vec2(width, 24.0);
    let hover_origin = ui.next_widget_position();
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| Rect::from_min_size(hover_origin, size).contains(pointer));
    let rail_height = 8.0;
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(
            Pos2::new(0.0, (size.y - rail_height) * 0.5),
            vec2(width, rail_height),
        ),
        theme.panel_light,
        5.0,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let radius = size.y / 2.5 + if hovered { 1.0 } else { 0.0 };
    let center_x = (width * t).clamp(radius, (width - radius).max(radius));
    stack.paint_circle(
        Pos2::new(center_x, size.y * 0.5),
        radius,
        Some(if hovered {
            UiColor::rgb(54, 54, 60)
        } else {
            theme.panel_light
        }),
        Some((theme.text, 1.0)),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id.clone());
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Slider,
        label: None,
        enabled: true,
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
        let usable = (response.rect.width() - radius * 2.0).max(1.0);
        let t = ((pointer.x - response.rect.left() - radius) / usable).clamp(0.0, 1.0);
        *value = min + t * span;
    }
    response
}

/// Draws a bipolar pan slider with a centre line and orange handle.
pub fn pan_slider(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    width: f32,
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let size = vec2(width, 22.0);
    let radius = 5.0;
    let mut stack = ui.stack(Padding::ZERO);
    let centre = width * 0.5;
    stack.paint_line(
        vec![Pos2::new(centre, 2.0), Pos2::new(centre, size.y - 2.0)],
        theme.grid_strong,
        1.0,
        size,
    );
    let t = value.midpoint(1.0).clamp(0.0, 1.0);
    let center_x = (width * t).clamp(radius, (width - radius).max(radius));
    stack.paint_circle(
        Pos2::new(center_x, size.y * 0.5),
        radius,
        Some(theme.playhead),
        Some((theme.text, 1.0)),
        size,
    );
    stack.set_min_size(size);
    let response = ui.add_with_response(stack, id.clone());
    ui.record_widget_info(WidgetInfo {
        id,
        widget_type: WidgetType::Slider,
        label: None,
        enabled: true,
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    height: f32,
) -> Response {
    let theme = Theme::default();
    let size = vec2(24.0, height);
    let hover_origin = ui.next_widget_position();
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| Rect::from_min_size(hover_origin, size).contains(pointer));
    let rail_width = 8.0;
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(
            Pos2::new((size.x - rail_width) * 0.5, 0.0),
            vec2(rail_width, height),
        ),
        theme.panel_light,
        rail_width * 0.5,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let radius = size.x / 2.5 + if hovered { 1.0 } else { 0.0 };
    let center_y = ((height - radius) - t * (height - radius * 2.0)).max(radius);
    stack.paint_circle(
        Pos2::new(size.x * 0.5, center_y),
        radius,
        Some(if hovered {
            UiColor::rgb(54, 54, 60)
        } else {
            theme.panel_light
        }),
        Some((theme.text, 1.0)),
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f32,
    min: f32,
    max: f32,
    height: f32,
) -> Response {
    let theme = Theme::default();
    let size = vec2(24.0, height);
    let rail_width = 8.0;
    let left = (size.x - rail_width) * 0.5;
    let right = size.x.midpoint(rail_width);
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect_filled(
        Rect::from_min_size(Pos2::new(left, 0.0), vec2(rail_width, height)),
        theme.panel_light,
        rail_width * 0.5,
    );
    let span = (max - min).max(f32::EPSILON);
    let t = ((*value - min) / span).clamp(0.0, 1.0);
    let radius = size.x / 2.5;
    let center_y = ((height - radius) - t * (height - radius * 2.0)).max(radius);
    stack.paint_rect_filled(
        Rect::from_min_max(Pos2::new(left, center_y), Pos2::new(right, height)),
        theme.accent_dim,
        rail_width * 0.5,
    );
    stack.paint_line(
        vec![Pos2::new(left, center_y), Pos2::new(right, center_y)],
        theme.text,
        1.5,
        size,
    );
    stack.paint_circle(
        Pos2::new(size.x * 0.5, center_y),
        radius,
        Some(theme.panel_light),
        Some((theme.text, 1.0)),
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
    ui: &mut ::teilbar_ui::UiBuilder,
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

/// Draws a drag value in an outlined, rounded box with an explicit text style.
pub fn drag_value_styled(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f64,
    speed: f64,
    style: UiTextStyle,
    _size: Vec2,
) -> Response {
    let mut child = ui.child();
    child.label_with_style(format!("{value:.2}"), style);
    let response = ui.add_with_response(child, id);
    if response.dragged() {
        *value += f64::from(ui.input().pointer_delta.x) * speed;
    }
    response
}

/// Draws a drag value whose label is placed as an overlay, allowing a
/// vertical offset without changing the row's flow height.
pub fn drag_value_overlay(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut f64,
    speed: f64,
    style: UiTextStyle,
    x_offset: f32,
    y_offset: f32,
) -> Response {
    let mut child = ui.child();
    // Keep a transparent sizing label so the row flow matches `drag_value`.
    let mut hidden = style.clone();
    hidden.color = UiColor::rgba(0, 0, 0, 0);
    child.label_with_style(format!("{value:.2}"), hidden);
    let response = ui.add_with_response(child, id);
    let mut label = ui.stack(::teilbar_ui::ui_layout::Padding::ZERO);
    label.label_centered(format!("{value:.2}"), style, response.rect.size());
    ui.overlay(
        label,
        response.rect.translate(egui::vec2(x_offset, y_offset)),
    );
    if response.dragged() {
        *value += f64::from(ui.input().pointer_delta.x) * speed;
    }
    response
}

/// Draws a rotary knob over `min..=max`.
pub fn knob(
    ui: &mut ::teilbar_ui::UiBuilder,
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
pub fn text_edit(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
) -> Response {
    text_edit_sized(ui, id, text, 180.0, false)
}

/// Draws a text field with an explicit width.
pub fn text_edit_sized(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
) -> Response {
    let rows = if multiline { 4 } else { 1 };
    text_edit_rows(ui, id, text, desired_width, multiline, rows)
}

/// Draws a text field with explicit width, multiline mode, and visible rows.
pub fn text_edit_rows(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
    rows: usize,
) -> Response {
    let theme = Theme::default();
    let style = label_style(theme);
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
    let visuals = ui.style().egui_style.visuals.clone();
    let field_rect = Rect::from_min_size(
        ui.next_widget_position(),
        egui::vec2(desired_width, ui.style().egui_style.spacing.interact_size.y),
    );
    let hovered = ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| field_rect.contains(pointer));
    let widget = if hovered {
        &visuals.widgets.hovered
    } else {
        &visuals.widgets.inactive
    };
    let appearance = ::teilbar_ui::ui_layout::TextEditAppearance {
        fill: color_from_egui(visuals.extreme_bg_color),
        stroke: Some((
            color_from_egui(widget.bg_stroke.color),
            widget.bg_stroke.width,
        )),
        corner: f32::from(widget.corner_radius.nw),
        expansion: if hovered { 0.5 } else { 0.0 },
        text_color: color_from_egui(visuals.text_color()),
        hint_color: color_from_egui(visuals.widgets.inactive.text_color()),
    };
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    hint: &str,
) -> Response {
    text_edit_with_options(ui, id, text, 180.0, false, Some(hint), false)
}

/// Draws a multiline text field with hint text shown while empty and unfocused.
pub fn text_edit_rows_hint(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    hint: &str,
    rows: usize,
) -> Response {
    text_edit_full(ui, id, text, 180.0, true, Some(hint), false, None, rows)
}

/// Draws a password field that masks its contents.
pub fn text_edit_password(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
) -> Response {
    text_edit_with_options(ui, id, text, 180.0, false, None, true)
}

fn text_edit_with_options(
    ui: &mut ::teilbar_ui::UiBuilder,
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    limit: usize,
) -> Response {
    text_edit_full(ui, id, text, 180.0, false, None, false, Some(limit), 1)
}

#[allow(clippy::too_many_arguments)]
fn text_edit_full(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    text: &mut String,
    desired_width: f32,
    multiline: bool,
    hint: Option<&str>,
    password: bool,
    char_limit: Option<usize>,
    rows: usize,
) -> Response {
    let theme = Theme::default();
    let style = label_style(theme);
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

fn word_range_at(
    ui: &::teilbar_ui::UiBuilder,
    text: &str,
    style: &UiTextStyle,
    x: f32,
) -> (usize, usize) {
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

fn cursor_at_x(ui: &::teilbar_ui::UiBuilder, text: &str, style: &UiTextStyle, x: f32) -> usize {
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

fn edit_text(
    ui: &mut ::teilbar_ui::UiBuilder,
    text: &mut String,
    state: &mut TextState,
    multiline: bool,
) {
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    let id = id.into();
    let style = ui.style().egui_style.clone();
    let text_style = select_label_style(ui);
    let selected = options.get(*value).copied().unwrap_or_default();
    let text_width = ui.measure_text(selected, &text_style, f32::INFINITY).x;
    let padding = style.spacing.button_padding;
    let size = vec2(
        (text_width + padding.x * 2.0 + 18.0).max(96.0),
        style.spacing.interact_size.y,
    );
    let visuals = select_visuals(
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
                Some(color_from_egui(visuals.weak_bg_fill)),
                Some((
                    color_from_egui(visuals.bg_stroke.color),
                    visuals.bg_stroke.width,
                )),
                f32::from(visuals.corner_radius.nw),
            );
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
            ui.paint_polygon(arrow, color_from_egui(visuals.fg_stroke.color), size);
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
        let (fill, stroke, corner) = select_menu_frame(ui);
        let mut list = ui.child_at(list_rect);
        list.paint_rect(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            Some(fill),
            stroke,
            corner,
        );
        let selection_fill = color_from_egui(style.visuals.selection.bg_fill);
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

fn select_sized(
    ui: &mut ::teilbar_ui::UiBuilder,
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
    let visuals = select_visuals(
        ui,
        &id,
        Rect::from_min_size(ui.next_widget_position(), size),
    );
    let mut text_style = ui.style().button.clone();
    text_style.color = color_from_egui(visuals.text_color());
    let response = ui.add_with_response(
        {
            let mut ui = ui.stack(Padding::ZERO);
            let frame = Rect::from_min_size(Pos2::ZERO, size).expand(visuals.expansion);
            ui.paint_rect(
                frame,
                Some(color_from_egui(visuals.weak_bg_fill)),
                Some((
                    color_from_egui(visuals.bg_stroke.color),
                    visuals.bg_stroke.width,
                )),
                f32::from(visuals.corner_radius.nw),
            );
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
            ui.paint_polygon(arrow, color_from_egui(visuals.fg_stroke.color), size);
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
        let (fill, stroke, corner) = select_menu_frame(ui);
        let mut list = ui.child_at(list_rect);
        list.paint_rect(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            Some(fill),
            stroke,
            corner,
        );
        let selection_fill = color_from_egui(style.visuals.selection.bg_fill);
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    let mut row = ui.row(6.0, Padding::ZERO);
    let response = combo_box(&mut row, id, value, open, options);
    row.label(label);
    ui.add(row);
    response
}

/// Draws a vertically scrolling viewport whose offset the caller persists.
pub fn scroll_area(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    offset: &mut Vec2,
    max_height: f32,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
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
        let viewport = response.rect;
        let track = Rect::from_min_size(
            Pos2::new(viewport.right() - 8.0, viewport.top()),
            vec2(8.0, viewport.height()),
        );
        let mut rail = ui.child_at(track);
        rail.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, track.size()),
            theme.panel_light,
            4.0,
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
            theme.grid_strong,
            3.0,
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

/// Draws a horizontally scrolling row of builder content.
pub fn horizontal_scroll_area(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    offset: &mut f32,
    max_width: f32,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let height = ui.available_size().y;
    let scroll_origin = ui.next_widget_position();
    let viewport_guess = Rect::from_min_size(scroll_origin, vec2(max_width, height));
    let known_max = ui
        .input()
        .scroll_metrics
        .get(&id)
        .map_or(0.0, |width| (width - max_width).max(0.0));
    let mut requested_offset = *offset;
    if ui
        .input()
        .pointer_pos
        .is_some_and(|pointer| viewport_guess.contains(pointer))
    {
        requested_offset -= ui.input().scroll_delta.x;
    }
    if known_max > 0.0 {
        requested_offset = requested_offset.clamp(0.0, known_max);
    }
    let build_offset = requested_offset;
    let mut content = ui.row(4.0, Padding::ZERO);
    let content_origin = content.layout_origin();
    content.translate_layout(scroll_origin - content_origin - vec2(build_offset, 0.0));
    build(&mut content);
    let content_width = content.size().x;
    ui.input_mut()
        .scroll_metrics
        .insert(id.clone(), content_width);
    let max_offset = (content_width - max_width).max(0.0);
    let drawn_offset = build_offset.clamp(0.0, max_offset);
    let response = ui.add_horizontal_scroll_area(
        content,
        id.clone(),
        vec2(drawn_offset, 0.0),
        Some(vec2(max_width, height)),
    );
    *offset = drawn_offset;
    if max_offset > 0.0 {
        let viewport = response.rect;
        let track = Rect::from_min_size(
            Pos2::new(viewport.left(), viewport.bottom() - 8.0),
            vec2(viewport.width(), 8.0),
        );
        let mut rail = ui.child_at(track);
        rail.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, track.size()),
            theme.panel_light,
            4.0,
        );
        ui.overlay(rail, track);
        let thumb_width =
            (viewport.width() * viewport.width() / content_width).clamp(24.0, viewport.width());
        let travel = (viewport.width() - thumb_width).max(0.0);
        let thumb_x = track.left() + travel * (drawn_offset / max_offset);
        let thumb = Rect::from_min_size(
            Pos2::new(thumb_x, track.top() + 1.0),
            vec2(thumb_width, 6.0),
        );
        let mut thumb_ui = ui.child_at(thumb);
        thumb_ui.paint_rect_filled(
            Rect::from_min_size(Pos2::ZERO, thumb.size()),
            theme.grid_strong,
            3.0,
        );
        let thumb_response = ui.overlay_with_response(thumb_ui, thumb, format!("{id}.thumb"));
        if (thumb_response.pressed() || thumb_response.dragged())
            && let Some(pointer) = ui.input().pointer_pos
            && travel > 0.0
        {
            let t = ((pointer.x - track.left() - thumb_width * 0.5) / travel).clamp(0.0, 1.0);
            *offset = t * max_offset;
        }
    }
    response
}

/// Draws a grouped frame around builder content.
pub fn group(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let mut content = ui.column(4.0, Padding::same(7.0));
    build(&mut content);
    let response = ui.add_with_response(content, id);
    let rect = response.rect;
    ui.paint_rect_at(
        rect.min,
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        None,
        Some((theme.grid, 1.0)),
        5.0,
    );
    response
}

fn dismiss_on_outside_click(
    ui: &::teilbar_ui::UiBuilder,
    open: &mut bool,
    anchor: Rect,
    panel: Rect,
) {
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    open: &mut bool,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let response = ui.button_with_id(id.clone(), label);
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        let width = response
            .rect
            .width()
            .max(ui.measure_text(label, &label_style(theme), f32::INFINITY).x + 24.0)
            .max(120.0);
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
        list.paint_rect(
            Rect::from_min_size(Pos2::ZERO, list_rect.size()),
            Some(theme.panel_light),
            Some((theme.grid_strong, 1.0)),
            4.0,
        );
        list.add(content);
        ui.overlay(list, list_rect);
        if ui.input().key_escape {
            *open = false;
        }
        dismiss_on_outside_click(ui, open, response.rect, list_rect);
    }
    response
}

/// Draws a textured image inside a button frame.
pub fn image_button(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    texture: &str,
    size: Vec2,
) -> Response {
    let theme = Theme::default();
    let size = size.max(vec2(24.0, 24.0));
    let mut stack = ui.stack(Padding::ZERO);
    stack.paint_rect(
        Rect::from_min_size(Pos2::ZERO, size),
        Some(theme.panel_light),
        Some((theme.grid, 1.0)),
        5.0,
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    color: &mut UiColor,
    open: &mut bool,
) -> Response {
    let theme = Theme::default();
    let id = id.into();
    let size = vec2(24.0, 24.0);
    let mut swatch = ui.stack(Padding::ZERO);
    let rect = Rect::from_min_size(Pos2::ZERO, size);
    swatch.paint_rect(rect, Some(*color), Some((theme.grid, 1.0)), 5.0);
    swatch.set_min_size(size);
    let response = ui.add_with_response(swatch, id.clone());
    paint_hover_background(ui, &response, theme, 5.0);
    if response.pressed() {
        *open = !*open;
    }
    if *open {
        let panel_rect = Rect::from_min_size(
            Pos2::new(response.rect.left(), response.rect.bottom() + 4.0),
            vec2(150.0, 112.0),
        );
        let mut panel = ui.child_at(panel_rect);
        panel.paint_rect(
            Rect::from_min_size(Pos2::ZERO, panel_rect.size()),
            Some(theme.panel_light),
            Some((theme.grid_strong, 1.0)),
            4.0,
        );
        let mut content = panel.column(4.0, Padding::same(6.0));
        let mut channels = [color.r, color.g, color.b, color.a];
        for (index, channel) in channels.iter_mut().enumerate() {
            let mut value = f32::from(*channel);
            let mut row = content.row_centered(6.0, Padding::ZERO);
            row.label(["R", "G", "B", "A"][index]);
            slider(
                &mut row,
                format!("{id}.channel.{index}"),
                &mut value,
                0.0,
                255.0,
                96.0,
            );
            content.add(row);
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
pub fn resize_handle(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    size: Vec2,
) -> Response {
    resize_handle_axis(ui, id, size, size.y > size.x)
}

/// Draws a resize handle with an explicit drag axis.
pub fn resize_handle_axis(
    ui: &mut ::teilbar_ui::UiBuilder,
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
pub fn hyperlink(ui: &mut ::teilbar_ui::UiBuilder, id: impl Into<String>, text: &str) -> Response {
    let theme = Theme::default();
    let style = UiTextStyle {
        font: UiFont::proportional(12.5),
        color: theme.accent,
    };
    let mut stack = ui.stack(Padding::ZERO);
    stack.label_with_style(text, style);
    ui.add_with_response(stack, id)
}

/// Draws an egui-style combo box using an externally owned open state.
pub fn combo_box(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
) -> Response {
    select(ui, id, value, open, options)
}

/// Draws an egui-style combo box with an explicit minimum width.
pub fn combo_box_sized(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    value: &mut usize,
    open: &mut bool,
    options: &[&str],
    width: f32,
) -> Response {
    select_sized(ui, id, value, open, options, width)
}

/// Horizontal scrollbar built from generic `UiBuilder` primitives.
///
/// `start` and `content`/`visible` use the same caller-defined units. Returns a
/// new `start` when the user clicks or drags the bar.
#[allow(clippy::too_many_arguments)]
pub fn horizontal_scrollbar(
    ui: &mut ::teilbar_ui::UiBuilder,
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

/// Draws an expandable section header.
pub fn collapsing_header(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    label: &str,
    open: &mut bool,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let mut row = ui.row_centered_visual(6.0, Padding::same(4.0));
    row.label_with_style(if *open { "v" } else { ">" }, label_style(theme));
    row.label_with_style(label, label_style(theme));
    let response = ui.add_with_response(row, id);
    paint_hover_background(ui, &response, theme, 3.0);
    if response.clicked() {
        *open = !*open;
    }
    if *open {
        let mut content = ui.column(4.0, Padding::symmetric(18.0, 4.0));
        build(&mut content);
        ui.add(content);
    }
    response
}

/// Adds a tooltip overlay when `response` is hovered.
pub fn tooltip(ui: &mut ::teilbar_ui::UiBuilder, response: &Response, text: &str) {
    if !response.hovered() {
        return;
    }
    let theme = Theme::default();
    let style = label_style(theme);
    let measured = ui.measure_text(text, &style, f32::INFINITY);
    let padding = 6.0;
    let pos = ui
        .input()
        .pointer_pos
        .map_or(response.rect.center(), |pointer| pointer + vec2(12.0, 12.0));
    let rect = Rect::from_min_size(pos, measured + vec2(padding * 2.0, 8.0));
    let mut tip = ui.child_at(rect);
    tip.paint_rect(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        Some(theme.panel_light),
        Some((theme.grid_strong, 1.0)),
        4.0,
    );
    let mut content = tip.column(0.0, Padding::symmetric(padding, 4.0));
    content.label_with_style(text, style);
    tip.add(content);
    tip.set_min_size(rect.size());
    ui.overlay_with_layer(tip, rect, UiLayer::Tooltip);
}

/// Places content at an explicit rectangle, like an egui area.
pub fn area(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    rect: Rect,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    rect: Rect,
    padding: Padding,
    fill: UiColor,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    width: f32,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let rect = Rect::from_min_size(screen.min, vec2(width, screen.height()));
    panel(
        ui,
        id,
        rect,
        Padding::symmetric(8.0, 2.0),
        theme.panel,
        build,
    )
}

/// Draws a panel that fills the top side of `screen`.
pub fn top_panel(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    height: f32,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    let rect = Rect::from_min_size(screen.min, vec2(screen.width(), height));
    panel(
        ui,
        id,
        rect,
        Padding::symmetric(8.0, 2.0),
        theme.panel,
        build,
    )
}

/// Draws a panel that fills the remaining screen area.
pub fn central_panel(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    let theme = Theme::default();
    panel(ui, id, screen, Padding::same(8.0), theme.panel, build)
}

/// Draws a popup panel anchored below `anchor` when `open` is set.
pub fn popup(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    anchor: Rect,
    open: &mut bool,
    width: f32,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> Response {
    if !*open {
        return ui.interact(id, Vec2::ZERO);
    }
    let theme = Theme::default();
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
    panel.paint_rect(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        Some(theme.panel_light),
        Some((theme.grid_strong, 1.0)),
        4.0,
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
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    screen: Rect,
    size: Vec2,
    title: &str,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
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
    ui: &mut ::teilbar_ui::UiBuilder,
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
///
/// Returns `true` when the built-in close button was pressed this frame.
pub fn window(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> bool {
    window_impl(ui, id, rect, title, build)
}

/// Draws a window with a title-bar close action.
///
/// Returns `true` when the close button was pressed this frame.
pub fn window_with_close(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> bool {
    window(ui, id, rect, title, build)
}

fn window_impl(
    ui: &mut ::teilbar_ui::UiBuilder,
    id: impl Into<String>,
    rect: &mut Rect,
    title: &str,
    build: impl FnOnce(&mut ::teilbar_ui::UiBuilder),
) -> bool {
    let theme = Theme::default();
    let id = id.into();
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
    panel.paint_rect(
        background,
        Some(theme.panel_light),
        Some((theme.grid_strong, 1.0)),
        6.0,
    );
    let mut layout = panel.column(4.0, Padding::ZERO);
    let mut title_row = layout.row_centered_visual(6.0, Padding::symmetric(8.0, 4.0));
    title_row.label_with_style(
        title,
        UiTextStyle {
            font: UiFont::proportional(18.0),
            color: theme.text,
        },
    );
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
        Some(theme.panel),
        Some((theme.grid, 1.0)),
        3.0,
    );
    collapse.label_centered(
        if collapsed { "+" } else { "-" },
        UiTextStyle {
            font: UiFont::monospace(12.0),
            color: theme.text,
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
        Some(theme.panel),
        Some((theme.grid, 1.0)),
        3.0,
    );
    close.label_centered(
        "×",
        UiTextStyle {
            font: UiFont::proportional(12.0),
            color: theme.text,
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
    panel.paint_rect_at(origin, header, Some(theme.app_bar), None, 5.0);
    // Square off the bottom corners so the header reads as a title bar.
    let header_base =
        Rect::from_min_size(Pos2::new(0.0, 1.0 + title_height - 5.0), vec2(size.x, 5.0));
    panel.paint_rect_at(origin, header_base, Some(theme.app_bar), None, 0.0);
    panel.paint_shape_at(
        origin,
        crate::ui_layout::UiShape::Line {
            points: vec![
                Pos2::new(1.0, 1.0 + title_height),
                Pos2::new(size.x - 1.0, 1.0 + title_height),
            ],
            color: theme.grid_strong,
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
            theme.grid_strong,
            1.5,
            handle_size,
        );
        handle.paint_line(
            vec![Pos2::new(8.0, 13.0), Pos2::new(13.0, 8.0)],
            theme.grid_strong,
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
