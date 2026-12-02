use egui::{Align2, Color32, FontId, Id, Rect, Sense, Stroke, Vec2};
use notwig_core::automation::AutomationTarget;
use notwig_core::{ClipPayload, ProjectDoc, TimeMus};

use crate::intent::UiIntent;
use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::state::EditFocus;
use crate::theme;
use crate::timeline::{BeatStrip, TimelineGrid};
use crate::widgets::line_editor::LineEditorConfig;
use crate::widgets::line_editor::show;

const HEADER_W: f32 = 150.0;
const RULER_H: f32 = 32.0;
const PANEL_H: f32 = 300.0;

impl NotwigUi {
    pub(crate) fn automation_editor_panel(
        &mut self,
        ctx: &egui::Context,
        doc: &ProjectDoc,
        runtime: &RuntimeView,
    ) {
        let Some(mut state) = self.automation_editor.clone() else {
            self.close_editor();
            return;
        };
        let Some(lane) = doc.automation.lanes.get(&state.lane_id).cloned() else {
            self.close_editor();
            return;
        };
        let Some(track) = doc.tracks.get(&lane.track_id) else {
            self.close_editor();
            return;
        };
        if !state.initialized {
            state.viewport.start = (runtime.play_start - TimeMus::new(4, 1)).max(TimeMus::zero());
            state.curve = lane.curve.clone();
            state.initialized = true;
        }
        let label = self
            .automation_parameter(doc, lane.track_id, lane.target)
            .map_or_else(
                || automation_target_label(lane.target),
                |param| format!("{} — {}", track.name, param.name),
            );
        let bar_length = doc.meta.bar_length();
        let beat_length = doc.meta.beat_length();
        let snap = self.state.snap;
        let open = crate::views::panel::bottom_panel_styled(
            ctx,
            crate::views::panel::PanelConfig {
                id: "automation_editor_panel",
                resizable: true,
                default_height: PANEL_H,
                min_height: 140.0,
                max_height: 650.0,
                collapse_height: 120.0,
                handle_id: "automation-editor-panel",
                handle_tooltip: "Drag down to close",
            },
            theme::PANEL,
            egui::Margin::same(0),
            |ui| {
                let width = ui.available_width().max(320.0);
                let height = ui.available_height().max(100.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
                let header =
                    Rect::from_min_max(rect.min, egui::pos2(rect.left() + HEADER_W, rect.bottom()));
                let content = Rect::from_min_max(egui::pos2(header.right(), rect.top()), rect.max);
                let ruler = Rect::from_min_size(content.min, Vec2::new(content.width(), RULER_H));
                let lanes =
                    Rect::from_min_max(egui::pos2(content.left(), ruler.bottom()), content.max);
                if ui.rect_contains_pointer(rect) && ui.input(|input| input.pointer.any_pressed()) {
                    self.edit_focus = EditFocus::AutomationEditor;
                }
                let ppb = state.viewport.pixels_per_beat.clamp(
                    crate::state::Viewport::MIN_PPB,
                    crate::state::Viewport::MAX_PPB,
                );
                let _grid = snap.step(ppb, bar_length);
                let timeline =
                    TimelineGrid::new(state.viewport.start, ppb, bar_length, beat_length, snap);
                let painter = ui.painter().clone();
                painter.rect_filled(rect, egui::CornerRadius::ZERO, theme::PANEL);
                painter.rect_filled(header, egui::CornerRadius::ZERO, theme::PANEL_LIGHT);
                painter.rect_filled(lanes, egui::CornerRadius::ZERO, theme::LANE);
                let strip_rect =
                    Rect::from_min_max(rect.min, egui::pos2(content.right(), rect.top() + RULER_H));
                let strip = BeatStrip {
                    grid: timeline,
                    header_width: HEADER_W,
                    header_label: None,
                    loop_range: doc
                        .transport
                        .loop_enabled
                        .then_some(doc.transport.loop_range)
                        .flatten(),
                    time_selection: state.time_selection,
                    play_start: runtime.play_start,
                    playhead: runtime.playhead,
                    show_play_start: true,
                    loop_bottom_inset: 10.0,
                };
                if let Some(action) =
                    strip.show(ui, strip_rect, Id::new(("automation-ruler", state.lane_id)))
                {
                    match action {
                        crate::timeline::BeatStripAction::Locate(beat) => {
                            self.emit(UiIntent::SetPlayStart(beat));
                        }
                        crate::timeline::BeatStripAction::SetLoop(range) => {
                            self.emit(UiIntent::SetLoopRange(range));
                        }
                    }
                }
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            rect.min,
                            egui::pos2(rect.left() + HEADER_W, rect.top() + RULER_H),
                        ))
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        ui.add_space(5.0);
                        ui.label(egui::RichText::new(&label).small().color(theme::TEXT_MUTED));
                        let value = state.curve.value_at(runtime.playhead, 0.0);
                        ui.label(
                            egui::RichText::new(format_value(value))
                                .monospace()
                                .color(Color32::WHITE),
                        );
                    },
                );
                draw_parent_content(&painter, doc, runtime, lane.track_id, timeline, lanes);
                let config = LineEditorConfig {
                    value_min: lane.value_min,
                    value_max: lane.value_max,
                    baseline: lane.bipolar.then_some(0.0),
                    fill_baseline: lane.bipolar.then_some(0.0),
                    min_time: None,
                    max_time: None,
                    format_value: Some(format_value),
                };
                let response = show(
                    ui,
                    lanes,
                    Id::new(("automation-line", state.lane_id)),
                    timeline,
                    &config,
                    &mut state.curve,
                    &mut state.selected,
                    &mut state.time_selection,
                    &mut state.line_state,
                );
                if response.committed {
                    self.emit(UiIntent::SetAutomationCurve {
                        lane_id: state.lane_id,
                        curve: state.curve.clone(),
                    });
                }
                true
            },
        );
        if !open {
            self.close_editor();
            return;
        }
        self.automation_editor = Some(state);
    }
}

fn format_value(value: f64) -> String {
    format!("{value:.3}")
}

fn automation_target_label(target: AutomationTarget) -> String {
    match target {
        AutomationTarget::Track { param, .. } => param.label().to_owned(),
        AutomationTarget::Device { .. } => "Device parameter".into(),
    }
}

fn draw_parent_content(
    painter: &egui::Painter,
    doc: &ProjectDoc,
    runtime: &RuntimeView,
    track_id: notwig_core::TrackId,
    timeline: TimelineGrid,
    lanes: Rect,
) {
    let Some(lane) = doc.arranger.lanes.get(&track_id) else {
        return;
    };
    let painter = painter.with_clip_rect(lanes);
    for clip_id in &lane.clips {
        let Some(clip) = doc.arranger.clips.get(clip_id) else {
            continue;
        };
        let x1 = timeline.x_for_beat(clip.range.start, lanes.left());
        let x2 = timeline.x_for_beat(clip.range.end, lanes.left());
        if x2 < lanes.left() || x1 > lanes.right() || x2 <= x1 {
            continue;
        }
        let clip_rect = Rect::from_min_max(
            egui::pos2(x1.max(lanes.left()), lanes.top() + 4.0),
            egui::pos2(x2.min(lanes.right()), lanes.bottom() - 4.0),
        );
        if clip_rect.width() <= 1.0 {
            continue;
        }
        let color = crate::timeline::clip_color(doc, clip);
        painter.rect_filled(
            clip_rect,
            egui::CornerRadius::same(3),
            color.gamma_multiply(0.16),
        );
        painter.rect_stroke(
            clip_rect,
            egui::CornerRadius::same(3),
            Stroke::new(1.0_f32, color.gamma_multiply(0.65)),
            egui::StrokeKind::Inside,
        );
        match &clip.payload {
            ClipPayload::Midi(midi) => {
                for note in &midi.notes {
                    let start = clip.range.start + note.start;
                    let end = start + note.length;
                    let nx1 = timeline
                        .x_for_beat(start, lanes.left())
                        .max(clip_rect.left());
                    let nx2 = timeline
                        .x_for_beat(end, lanes.left())
                        .min(clip_rect.right());
                    if nx2 <= nx1 {
                        continue;
                    }
                    let t = f32::from(note.pitch) / 127.0;
                    let y = clip_rect.bottom() - t * clip_rect.height();
                    painter.line_segment(
                        [egui::pos2(nx1, y), egui::pos2(nx2, y)],
                        Stroke::new(2.0_f32, color.gamma_multiply(0.9)),
                    );
                }
            }
            ClipPayload::Audio(audio) => {
                if let Some(waveform) = runtime.waveforms.get(&audio.asset_id) {
                    crate::waveform::draw_waveform(
                        &painter,
                        clip_rect,
                        clip_rect,
                        waveform,
                        audio.source_start_sample,
                        audio.source_end_sample,
                        None,
                    );
                }
            }
        }
        painter.text(
            egui::pos2(clip_rect.left() + 3.0, clip_rect.top() + 2.0),
            Align2::LEFT_TOP,
            clip.name.as_deref().unwrap_or("Clip"),
            FontId::monospace(9.0),
            color,
        );
    }
}
