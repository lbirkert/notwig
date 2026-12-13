//! Automation editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::state::{AppEditorState, AppShellState, AppTimelineState, AutomationDrag};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::{CurvePoint, ProjectDoc};
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use teilbar_ui::UiBuilder;
const POINT_HIT_RADIUS: f32 = 9.0;

use crate::PACK;

use teilbar::prelude::*;

/// Draws the automation editor.
#[teilbar_ext_trait]
pub trait AutomationEditor {
    async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder)
    -> Result<UiBuilder, ExtensionError>;
}

/// Point for the automation editor. At most one implementation; none means use the host default.
#[teilbar_ext_point(PACK, AutomationEditor, count = 1)]
pub struct AutomationEditorEp;

/// Core implementation: draws the automation editor directly with
/// the document and UI state slices fetched through their extension points.
#[derive(Debug, Clone, Copy, Default)]
pub struct CoreAutomationEditor;

pub(crate) struct AutomationEditorUi {
    shell: AppShellState,
    timeline: AppTimelineState,
    editors: AppEditorState,
}

impl AutomationEditorUi {
    fn emit(&mut self, intent: crate::shell::intent::UiIntent) {
        self.shell.emit(intent);
    }
}

impl AutomationEditor for CoreAutomationEditor {
    async fn draw(
        &self,
        cx: &ExtensionContext,
        ui: UiBuilder,
    ) -> Result<UiBuilder, ExtensionError> {
        let doc = cx.extension(crate::AppDocumentEp).get().await?;
        let mut state = AutomationEditorUi {
            shell: cx.extension(crate::AppShellEp).get().await?,
            timeline: cx.extension(crate::AppTimelineEp).get().await?,
            editors: cx.extension(crate::AppEditorEp).get().await?,
        };
        let result = self.draw_region(&mut state, &doc, ui);
        cx.extension(crate::AppShellEp).set(state.shell).await?;
        cx.extension(crate::AppTimelineEp)
            .set(state.timeline)
            .await?;
        cx.extension(crate::AppEditorEp).set(state.editors).await?;
        Ok(result)
    }
}

/// Registers the automation editor point.
pub fn load(pack: &mut ExtensionPack) {
    pack.defines(AutomationEditorEp);
    pack.adds(AutomationEditorEp, || CoreAutomationEditor);
}

#[allow(clippy::unused_self, clippy::trivially_copy_pass_by_ref)]
impl CoreAutomationEditor {
    pub(crate) fn draw_region(
        &self,
        state: &mut AutomationEditorUi,
        doc: &ProjectDoc,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        let Some(mut editor) = state.editors.automation_editor.take() else {
            return ui;
        };
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::ZERO, size),
                theme.panel_light,
                0.0,
            );
            ui_scope!(ui.column(6.0, Padding::same(10.0)), {
                ui.label_with_style(
                    format!("Automation · {:?}", editor.lane_id),
                    UiTextStyle {
                        font: UiFont::proportional(15.0),
                        color: theme.text,
                    },
                );
                ui.label_with_style(
                    format!(
                        "{} point(s) · {} selected",
                        editor.curve.len(),
                        editor.selected.len()
                    ),
                    UiTextStyle {
                        font: UiFont::proportional(11.0),
                        color: theme.text_muted,
                    },
                );

                let curve_rect = Rect::from_min_size(
                    Pos2::new(ui.min_rect().min.x + 10.0, ui.min_rect().min.y + 64.0),
                    vec2((width - 20.0).max(1.0), (height - 84.0).max(100.0)),
                );
                let mut curve_ui = ui.child_at(curve_rect);
                curve_ui.paint_rect_filled(
                    Rect::from_min_size(Pos2::ZERO, curve_rect.size()),
                    theme.panel,
                    0.0,
                );

                let points = editor.curve.points().to_vec();
                let (min_time, time_span, min_value, value_span) =
                    mapping(&editor, &points, curve_rect);
                let width = curve_rect.width().max(1.0);
                let height = curve_rect.height().max(1.0);
                let x_of = |time: f64| ((time - min_time) / time_span) as f32 * width;
                let y_of = |value: f64| (1.0 - (value - min_value) / value_span) as f32 * height;
                let time_at = |x: f32| min_time + f64::from(x) / f64::from(width) * time_span;
                let value_at =
                    |y: f32| min_value + (1.0 - f64::from(y) / f64::from(height)) * value_span;

                if !points.is_empty() {
                    let line_points = points
                        .iter()
                        .map(|point| Pos2::new(x_of(point.time.as_f64()), y_of(point.value)))
                        .collect::<Vec<_>>();
                    if line_points.len() > 1 {
                        curve_ui.paint_line(line_points, theme.accent, 1.5, curve_rect.size());
                    }
                }
                for (index, point) in points.iter().enumerate() {
                    let selected = editor.selected.contains(&index);
                    let center = Pos2::new(x_of(point.time.as_f64()), y_of(point.value));
                    curve_ui.paint_circle(
                        center,
                        if selected { 5.0 } else { 4.0 },
                        Some(if selected {
                            theme.selection
                        } else {
                            theme.text
                        }),
                        Some((theme.panel, 1.0)),
                        curve_rect.size(),
                    );
                }
                ui.overlay(curve_ui, curve_rect);

                let pointer = ui.input().pointer_pos;
                let pressed = ui.input().pointer_pressed;
                let released = ui.input().pointer_released;
                let additive = ui.input().command || ui.input().shift;
                let now = ui.input().time;
                let mut commit = false;

                let mut hit = None;
                if let Some(pointer) = pointer
                    && curve_rect.contains(pointer)
                {
                    let local = pointer - curve_rect.min.to_vec2();
                    hit = points.iter().enumerate().find_map(|(index, point)| {
                        let center = Pos2::new(x_of(point.time.as_f64()), y_of(point.value));
                        (center.distance(local) <= POINT_HIT_RADIUS).then_some(index)
                    });
                }

                let double_clicked = if pressed
                    && let Some(pointer) = pointer
                    && curve_rect.contains(pointer)
                {
                    let double = editor.last_click.is_some_and(|(time, last)| {
                        now - time < 0.35 && last.distance(pointer) < 5.0
                    });
                    editor.last_click = Some((now, pointer));
                    double
                } else {
                    false
                };

                if pressed
                    && let Some(pointer) = pointer
                    && curve_rect.contains(pointer)
                    && hit.is_none()
                {
                    if !additive {
                        editor.selected.clear();
                    }
                    if double_clicked {
                        let local = pointer - curve_rect.min.to_vec2();
                        let time = time_at(local.x).max(0.0);
                        let value = value_at(local.y);
                        if editor.add_point(time, value) {
                            commit = true;
                        }
                    }
                }

                if pressed && let Some(index) = hit {
                    if additive {
                        if !editor.selected.remove(&index) {
                            editor.selected.insert(index);
                        }
                    } else if !editor.selected.contains(&index) {
                        editor.selected.clear();
                        editor.selected.insert(index);
                    }
                    if let Some(pointer) = pointer {
                        editor.drag = Some(AutomationDrag {
                            last: pointer,
                            min_time,
                            time_span,
                            min_value,
                            value_span,
                        });
                    }
                }

                if let Some(pointer) = pointer
                    && let Some(drag) = editor.drag.as_ref()
                {
                    let local = pointer - curve_rect.min.to_vec2();
                    let last = drag.last - curve_rect.min.to_vec2();
                    let delta_time =
                        f64::from(local.x - last.x) / f64::from(width) * drag.time_span;
                    let delta_value =
                        -f64::from(local.y - last.y) / f64::from(height) * drag.value_span;
                    if (delta_time != 0.0 || delta_value != 0.0)
                        && editor.move_selected(delta_time, delta_value)
                    {
                        commit = true;
                    }
                    if let Some(drag) = editor.drag.as_mut() {
                        drag.last = pointer;
                    }
                }

                if released && editor.drag.take().is_some() {
                    commit = true;
                }

                if ui.input().key_delete && editor.delete_selected() {
                    commit = true;
                }
                let input = ui.input();
                let (left, right, up, down) = (
                    input.key_left,
                    input.key_right,
                    input.key_up,
                    input.key_down,
                );
                let delta_time = i32::from(right) - i32::from(left);
                let delta_value = f64::from(i32::from(up) - i32::from(down)) * value_span * 0.01;
                if (delta_time != 0 || delta_value != 0.0) && !editor.selected.is_empty() {
                    let ppb = state.timeline.viewport.pixels_per_beat.max(0.001);
                    let grid = state.timeline.snap.step(ppb, doc.meta.bar_length());
                    let step = if delta_time < 0 {
                        notwig_core::TimeMus::zero() - grid
                    } else {
                        grid
                    };
                    let mut points = editor.curve.points().to_vec();
                    let selection = editor.selected.clone();
                    for index in selection {
                        if let Some(point) = points.get_mut(index) {
                            point.time = (point.time + step).max(notwig_core::TimeMus::zero());
                            point.value += delta_value;
                        }
                    }
                    if let Ok(curve) = notwig_core::Curve::from_points(points) {
                        editor.curve = curve;
                        commit = true;
                    }
                }

                if commit {
                    state.emit(crate::shell::intent::UiIntent::SetAutomationCurve {
                        lane_id: editor.lane_id,
                        curve: editor.curve.clone(),
                    });
                }
            });
            ui.set_min_size(size);
        });
        state.editors.automation_editor = Some(editor);
        ui
    }
}

fn mapping(
    editor: &crate::state::AutomationEditorState,
    points: &[CurvePoint],
    curve_rect: Rect,
) -> (f64, f64, f64, f64) {
    let mut min_time = points
        .iter()
        .map(|point| point.time.as_f64())
        .fold(f64::INFINITY, f64::min);
    let mut max_time = points
        .iter()
        .map(|point| point.time.as_f64())
        .fold(f64::NEG_INFINITY, f64::max);
    let mut min_value = points
        .iter()
        .map(|point| point.value)
        .fold(f64::INFINITY, f64::min);
    let mut max_value = points
        .iter()
        .map(|point| point.value)
        .fold(f64::NEG_INFINITY, f64::max);
    if !min_time.is_finite() {
        min_time = editor.viewport.start.as_f64();
        max_time = min_time
            + f64::from(curve_rect.width()) / f64::from(editor.viewport.pixels_per_beat.max(0.001));
    }
    if !min_value.is_finite() {
        min_value = 0.0;
        max_value = 1.0;
    }
    if (max_time - min_time).abs() < f64::EPSILON {
        max_time = min_time + 4.0;
    }
    if (max_value - min_value).abs() < f64::EPSILON {
        min_value -= 0.5;
        max_value += 0.5;
    }
    (
        min_time,
        max_time - min_time,
        min_value,
        max_value - min_value,
    )
}
