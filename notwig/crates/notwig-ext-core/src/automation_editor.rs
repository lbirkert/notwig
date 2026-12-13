//! Automation editor extension definition.
//!
//! The built-in implementation lives in `notwig-shell`; this module owns only
//! the contract and point so the pane can be replaced by an extension pack.

use crate::state::{AppEditorState, AppShellState, AppTimelineState, AutomationDrag};
use egui::emath::{Pos2, Rect, vec2};
use notwig_core::{ClipPayload, ProjectDoc, TimeMus};
use notwig_ui::Sense;
use notwig_ui::Theme;
use notwig_ui::ui_layout::{Padding, UiFont, UiTextStyle};
use teilbar_ui::UiBuilder;
const POINT_HIT_RADIUS: f32 = 9.0;
const HEADER_WIDTH: f32 = 150.0;
const RULER_HEIGHT: f32 = 32.0;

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
        let doc = crate::state::take::<notwig_core::ProjectDoc>(cx);
        let transport = crate::state::take::<crate::state::TransportView>(cx);
        let mut state = AutomationEditorUi {
            shell: crate::state::take::<crate::state::AppShellState>(cx),
            timeline: crate::state::take::<crate::state::AppTimelineState>(cx),
            editors: crate::state::take::<crate::state::AppEditorState>(cx),
        };
        let result = self.draw_region(&mut state, &doc, &transport, ui);
        crate::state::store(cx, state.shell);
        crate::state::store(cx, state.timeline);
        crate::state::store(cx, state.editors);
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
        transport: &crate::state::TransportView,
        mut ui: UiBuilder,
    ) -> UiBuilder {
        let Some(mut editor) = state.editors.automation_editor.take() else {
            return ui;
        };
        let Some(lane) = doc.automation.lanes.get(&editor.lane_id).cloned() else {
            state.editors.automation_editor = None;
            return ui;
        };
        let Some(track) = doc.tracks.get(&lane.track_id) else {
            state.editors.automation_editor = None;
            return ui;
        };
        if !editor.initialized {
            editor.viewport.start =
                (transport.play_start - TimeMus::new(4, 1)).max(TimeMus::zero());
            editor.initialized = true;
        }
        let label = automation_label(doc, &lane, &track.name);
        let theme = Theme::default();
        let width = ui.available_size().x.max(1.0);
        let height = ui.available_size().y.max(1.0);
        let size = vec2(width, height);
        let header_rect = Rect::from_min_size(Pos2::ZERO, vec2(HEADER_WIDTH.min(width), height));
        let ruler_rect = Rect::from_min_size(
            Pos2::new(header_rect.right(), 0.0),
            vec2((width - header_rect.width()).max(1.0), RULER_HEIGHT),
        );
        let lanes_rect = Rect::from_min_max(
            Pos2::new(ruler_rect.left(), RULER_HEIGHT),
            Pos2::new(width, height),
        );
        ui_scope!(ui.stack(Padding::ZERO), {
            ui.paint_rect_filled(Rect::from_min_size(Pos2::ZERO, size), theme.panel, 0.0);
            ui.paint_rect_filled(header_rect, theme.panel_light, 0.0);
            ui.paint_rect_filled(lanes_rect, theme.lane, 0.0);

            let ppb = editor.viewport.pixels_per_beat.clamp(
                crate::state::Viewport::MIN_PPB,
                crate::state::Viewport::MAX_PPB,
            );
            editor.viewport.pixels_per_beat = ppb;

            let mut background = ui.child_at(lanes_rect);
            draw_grid(&mut background, &editor, doc, lanes_rect, &theme);
            draw_parent_content(
                &mut background,
                doc,
                lane.track_id,
                &editor,
                lanes_rect,
                &theme,
            );
            ui.overlay(background, lanes_rect);

            let mut curve_ui = ui.child_at(lanes_rect);
            let points = editor.curve.points().to_vec();
            let value_span = (lane.value_max - lane.value_min).max(f64::EPSILON);
            let x_of =
                |time: f64| ((time - editor.viewport.start.as_f64()) * f64::from(ppb)) as f32;
            let y_of = |value: f64| {
                (1.0 - (value - lane.value_min) / value_span) as f32 * lanes_rect.height()
            };
            let time_at = |x: f32| editor.viewport.start.as_f64() + f64::from(x) / f64::from(ppb);
            let value_at = |y: f32| {
                lane.value_min
                    + (1.0 - f64::from(y) / f64::from(lanes_rect.height().max(1.0))) * value_span
            };

            if lane.bipolar {
                let center = y_of(0.0);
                curve_ui.paint_line(
                    vec![
                        Pos2::new(0.0, center),
                        Pos2::new(lanes_rect.width(), center),
                    ],
                    theme.grid_strong,
                    1.0,
                    lanes_rect.size(),
                );
            }
            if let Some(selection) = editor.time_selection {
                let x0 = x_of(selection.start.as_f64()).clamp(0.0, lanes_rect.width());
                let x1 = x_of(selection.end.as_f64()).clamp(0.0, lanes_rect.width());
                if x1 > x0 {
                    curve_ui.paint_rect_filled(
                        Rect::from_min_size(Pos2::new(x0, 0.0), vec2(x1 - x0, lanes_rect.height())),
                        UiColor::rgba(255, 210, 120, 34),
                        0.0,
                    );
                }
            }
            if !points.is_empty() {
                let line_points = points
                    .iter()
                    .map(|point| Pos2::new(x_of(point.time.as_f64()), y_of(point.value)))
                    .collect::<Vec<_>>();
                if line_points.len() > 1 {
                    curve_ui.paint_line(line_points, theme.accent, 1.5, lanes_rect.size());
                }
            }
            for (index, point) in points.iter().enumerate() {
                let selected = editor.selected.contains(&index);
                let center = Pos2::new(x_of(point.time.as_f64()), y_of(point.value));
                if !(-10.0..=lanes_rect.width() + 10.0).contains(&center.x) {
                    continue;
                }
                curve_ui.paint_circle(
                    center,
                    if selected { 5.0 } else { 4.0 },
                    Some(if selected {
                        theme.selection
                    } else {
                        theme.text
                    }),
                    Some((theme.panel, 1.0)),
                    lanes_rect.size(),
                );
            }
            ui.overlay(curve_ui, lanes_rect);

            let mut ruler_ui = ui.child_at(ruler_rect);
            if let Some(beat) =
                draw_ruler(&mut ruler_ui, &editor, doc, transport, ruler_rect, &theme)
            {
                state.emit(crate::shell::intent::UiIntent::SetPlayStart(beat));
            }
            ui.overlay(ruler_ui, ruler_rect);

            let header_x = header_rect.left() + 10.0;
            ui.paint_text(
                Pos2::new(header_x, 8.0),
                label,
                UiTextStyle {
                    font: UiFont::proportional(11.0),
                    color: theme.text_muted,
                },
            );
            let value = editor
                .curve
                .value_at(transport.playhead, lane.value_at(transport.playhead, 0.0));
            ui.paint_text(
                Pos2::new(header_x, 26.0),
                format!("{value:.3}"),
                UiTextStyle {
                    font: UiFont::monospace(12.0),
                    color: theme.text,
                },
            );

            let pointer = ui.input().pointer_pos;
            let pressed = ui.input().pointer_pressed;
            let released = ui.input().pointer_released;
            let additive = ui.input().command || ui.input().shift;
            let now = ui.input().time;
            let mut commit = false;

            let mut hit = None;
            if let Some(pointer) = pointer
                && lanes_rect.contains(pointer)
            {
                let local = pointer - lanes_rect.min.to_vec2();
                hit = points.iter().enumerate().find_map(|(index, point)| {
                    let center = Pos2::new(x_of(point.time.as_f64()), y_of(point.value));
                    (center.distance(local) <= POINT_HIT_RADIUS).then_some(index)
                });
            }

            let double_clicked = if pressed
                && let Some(pointer) = pointer
                && lanes_rect.contains(pointer)
            {
                let double = editor
                    .last_click
                    .is_some_and(|(time, last)| now - time < 0.35 && last.distance(pointer) < 5.0);
                editor.last_click = Some((now, pointer));
                double
            } else {
                false
            };

            if pressed
                && let Some(pointer) = pointer
                && lanes_rect.contains(pointer)
                && hit.is_none()
            {
                if !additive {
                    editor.selected.clear();
                }
                if double_clicked {
                    let local = pointer - lanes_rect.min.to_vec2();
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
                        min_time: editor.viewport.start.as_f64(),
                        time_span: f64::from(lanes_rect.width()) / f64::from(ppb),
                        min_value: lane.value_min,
                        value_span,
                    });
                }
            }

            if let Some(pointer) = pointer
                && let Some(drag) = editor.drag.as_ref()
            {
                let local = pointer - lanes_rect.min.to_vec2();
                let last = drag.last - lanes_rect.min.to_vec2();
                let delta_time = f64::from(local.x - last.x)
                    / f64::from(lanes_rect.width().max(1.0))
                    * drag.time_span;
                let delta_value = -f64::from(local.y - last.y)
                    / f64::from(lanes_rect.height().max(1.0))
                    * drag.value_span;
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
            ui.set_min_size(size);
        });
        state.editors.automation_editor = Some(editor);
        ui
    }
}

fn draw_grid(
    ui: &mut UiBuilder,
    editor: &crate::state::AutomationEditorState,
    doc: &ProjectDoc,
    rect: Rect,
    theme: &Theme,
) {
    let ppb = editor.viewport.pixels_per_beat.max(0.001);
    let bar_length = doc.meta.bar_length().as_f64();
    let start = editor.viewport.start.as_f64();
    let first_bar = (start / bar_length).floor().max(0.0) as u64;
    let mut bar = first_bar;
    loop {
        let x = ((bar as f64 * bar_length - start) as f32) * ppb;
        if x > rect.width() {
            break;
        }
        if x >= 0.0 {
            ui.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, rect.height())],
                theme.grid,
                1.0,
                rect.size(),
            );
        }
        bar += 1;
        if bar > first_bar + 4096 {
            break;
        }
    }
}

fn draw_ruler(
    ui: &mut UiBuilder,
    editor: &crate::state::AutomationEditorState,
    doc: &ProjectDoc,
    transport: &crate::state::TransportView,
    rect: Rect,
    theme: &Theme,
) -> Option<TimeMus> {
    ui.paint_rect_filled(
        Rect::from_min_size(Pos2::ZERO, rect.size()),
        theme.panel_light,
        0.0,
    );
    let ppb = editor.viewport.pixels_per_beat.max(0.001);
    let start = editor.viewport.start.as_f64();
    let bar_length = doc.meta.bar_length().as_f64();
    let first_bar = (start / bar_length).floor().max(0.0) as u64;
    let mut bar = first_bar;
    loop {
        let x = ((bar as f64 * bar_length - start) as f32) * ppb;
        if x > rect.width() {
            break;
        }
        if x >= 0.0 {
            ui.paint_line(
                vec![Pos2::new(x, 0.0), Pos2::new(x, rect.height())],
                theme.grid,
                1.0,
                rect.size(),
            );
            ui.paint_text(
                Pos2::new(x + 3.0, rect.height() - 14.0),
                format!("{}", bar + 1),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color: theme.text_muted,
                },
            );
        }
        bar += 1;
        if bar > first_bar + 4096 {
            break;
        }
    }
    let x_of = |time: TimeMus| ((time.as_f64() - start) as f32 * ppb).clamp(0.0, rect.width());
    if let Some(selection) = editor.time_selection {
        let x0 = x_of(selection.start);
        let x1 = x_of(selection.end);
        if x1 > x0 {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(x0, 0.0), vec2(x1 - x0, rect.height())),
                UiColor::rgba(255, 210, 120, 34),
                0.0,
            );
        }
    }
    if doc.transport.loop_enabled
        && let Some(range) = doc.transport.loop_range
    {
        let x0 = x_of(range.start);
        let x1 = x_of(range.end);
        if x1 > x0 {
            ui.paint_rect_filled(
                Rect::from_min_size(Pos2::new(x0, 4.0), vec2(x1 - x0, rect.height() - 8.0)),
                UiColor::rgba(66, 69, 77, 220),
                2.0,
            );
        }
    }
    let play_start = x_of(transport.play_start);
    ui.paint_line(
        vec![
            Pos2::new(play_start, rect.height() * 0.5),
            Pos2::new(play_start, rect.height()),
        ],
        theme.text,
        1.0,
        rect.size(),
    );
    let playhead = x_of(transport.playhead);
    ui.paint_line(
        vec![Pos2::new(playhead, 0.0), Pos2::new(playhead, rect.height())],
        theme.playhead,
        1.5,
        rect.size(),
    );

    let response_id = ui.next_auto_id();
    let response = ui.interact_at(response_id, rect, Sense::CLICK_AND_DRAG);
    if (response.clicked() || response.dragged())
        && let Some(pointer) = response.interact_pointer_pos()
    {
        return Some(editor.viewport.x_to_beat(pointer.x, rect.left()));
    }
    None
}

fn draw_parent_content(
    ui: &mut UiBuilder,
    doc: &ProjectDoc,
    track_id: notwig_core::TrackId,
    editor: &crate::state::AutomationEditorState,
    rect: Rect,
    theme: &Theme,
) {
    let Some(lane) = doc.arranger.lanes.get(&track_id) else {
        return;
    };
    let ppb = editor.viewport.pixels_per_beat.max(0.001);
    let start_time = editor.viewport.start.as_f64();
    for clip_id in &lane.clips {
        let Some(clip) = doc.arranger.clips.get(clip_id) else {
            continue;
        };
        let x1 = ((clip.range.start.as_f64() - start_time) as f32 * ppb).max(0.0);
        let x2 = ((clip.range.end.as_f64() - start_time) as f32 * ppb).min(rect.width());
        if x2 <= x1 {
            continue;
        }
        let clip_rect = Rect::from_min_size(
            Pos2::new(x1, 4.0),
            vec2(x2 - x1, (rect.height() - 8.0).max(1.0)),
        );
        let color = match &clip.payload {
            ClipPayload::Audio(_) => UiColor::rgba(96, 158, 240, 30),
            ClipPayload::Midi(_) => UiColor::rgba(126, 170, 96, 30),
        };
        ui.paint_rect_filled(clip_rect, color, 3.0);
        ui.paint_rect_stroke(
            clip_rect,
            match &clip.payload {
                ClipPayload::Audio(_) => UiColor::rgba(96, 158, 240, 150),
                ClipPayload::Midi(_) => UiColor::rgba(126, 170, 96, 150),
            },
            1.0,
            3.0,
        );
        if let ClipPayload::Midi(midi) = &clip.payload {
            for note in &midi.notes {
                let start = clip.range.start + note.start;
                let end = start + note.length;
                let nx1 = ((start.as_f64() - start_time) as f32 * ppb)
                    .max(clip_rect.left())
                    .min(clip_rect.right());
                let nx2 = ((end.as_f64() - start_time) as f32 * ppb)
                    .max(clip_rect.left())
                    .min(clip_rect.right());
                if nx2 <= nx1 {
                    continue;
                }
                let t = f32::from(note.pitch) / 127.0;
                let y = clip_rect.bottom() - t * clip_rect.height();
                ui.paint_line(
                    vec![Pos2::new(nx1, y), Pos2::new(nx2, y)],
                    theme.clip_midi,
                    1.5,
                    rect.size(),
                );
            }
        }
        if let Some(name) = clip.name.as_deref() {
            ui.paint_text(
                Pos2::new(clip_rect.left() + 3.0, clip_rect.top() + 2.0),
                name.chars().take(20).collect::<String>(),
                UiTextStyle {
                    font: UiFont::monospace(9.0),
                    color: theme.text_muted,
                },
            );
        }
    }
}

fn automation_label(
    doc: &ProjectDoc,
    lane: &notwig_core::AutomationLane,
    track_name: &str,
) -> String {
    match lane.target {
        notwig_core::AutomationTarget::Track { param, .. } => {
            format!("{track_name} — {}", param.label())
        }
        notwig_core::AutomationTarget::Device { device_id, .. } => {
            let name = doc
                .devices
                .get(&device_id)
                .and_then(|device| device.name.clone())
                .unwrap_or_else(|| "Device".into());
            format!("{track_name} — {name}")
        }
    }
}
