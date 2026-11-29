use egui::{Align2, CornerRadius, FontId, Rect, Sense, Stroke, Vec2};
use notwig_core::automation::AutomationLane;
use notwig_core::{AutomationTarget, ProjectDoc, TimeMus, TrackId};

use crate::runtime::RuntimeView;
use crate::shell::NotwigUi;
use crate::theme;
use crate::timeline::TimelineGrid;

const AUTOMATION_ROW_H: f32 = 34.0;

impl NotwigUi {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn automation_lane_row(
        &mut self,
        ui: &mut egui::Ui,
        doc: &ProjectDoc,
        track_id: TrackId,
        lane: &AutomationLane,
        header_w: f32,
        ppb: f32,
        start: TimeMus,
        runtime: &RuntimeView,
    ) {
        let width = ui.available_width().max(320.0);
        let (row_rect, response) =
            ui.allocate_exact_size(Vec2::new(width, AUTOMATION_ROW_H), Sense::click());
        let header_rect = Rect::from_min_max(
            row_rect.min,
            egui::pos2(
                row_rect.left() + header_w.min(row_rect.width()),
                row_rect.bottom(),
            ),
        );
        let lane_rect = Rect::from_min_max(
            egui::pos2(header_rect.right(), row_rect.top()),
            row_rect.max,
        );
        let painter = ui.painter();
        painter.rect_filled(header_rect, CornerRadius::ZERO, theme::APP_BAR);
        painter.rect_filled(lane_rect, CornerRadius::ZERO, theme::ARRANGER_BG);
        let label = self
            .automation_parameter(doc, track_id, lane.target)
            .map_or_else(|| automation_target_label(lane.target), |param| param.name);
        painter.text(
            egui::pos2(header_rect.left() + 28.0, header_rect.center().y),
            Align2::LEFT_CENTER,
            &label,
            FontId::proportional(10.5),
            theme::TEXT_MUTED,
        );
        painter.text(
            egui::pos2(header_rect.right() - 8.0, header_rect.center().y),
            Align2::RIGHT_CENTER,
            if lane.bipolar { "±" } else { "0..1" },
            FontId::monospace(9.0),
            theme::TEXT_MUTED,
        );
        let timeline = TimelineGrid::new(
            start,
            ppb,
            doc.meta.bar_length(),
            doc.meta.beat_length(),
            self.state.snap,
        );
        let painter = painter.with_clip_rect(lane_rect);
        if lane.bipolar {
            let y = lane_rect.center().y;
            painter.line_segment(
                [
                    egui::pos2(lane_rect.left(), y),
                    egui::pos2(lane_rect.right(), y),
                ],
                Stroke::new(1.0_f32, theme::GRID),
            );
        }
        if lane.curve.is_empty() {
            return;
        }
        let min = lane.value_min;
        let max = lane.value_max;
        let y_for = |value: f64| {
            let t = ((value - min) / (max - min).max(f64::EPSILON)).clamp(0.0, 1.0) as f32;
            lane_rect.bottom() - 5.0 - t * (lane_rect.height() - 10.0)
        };
        let mut polyline = Vec::new();
        let mut x = lane_rect.left();
        while x <= lane_rect.right() {
            let time = timeline.beat_for_x(x, lane_rect.left());
            let value = lane.curve.value_at(time, min);
            polyline.push(egui::pos2(x, y_for(value)));
            x += 4.0;
        }
        if polyline.len() >= 2 {
            painter.add(egui::Shape::line(
                polyline,
                Stroke::new(1.5_f32, theme::ACCENT),
            ));
        }
        for point in lane.curve.points() {
            let x = timeline.x_for_beat(point.time, lane_rect.left());
            if x < lane_rect.left() - 2.0 || x > lane_rect.right() + 2.0 {
                continue;
            }
            painter.circle_filled(egui::pos2(x, y_for(point.value)), 3.0, theme::ACCENT);
        }
        if response.double_clicked() {
            self.start_automation_by_lane(doc, lane, runtime);
        }
    }

    fn start_automation_by_lane(
        &mut self,
        _doc: &ProjectDoc,
        lane: &AutomationLane,
        _runtime: &RuntimeView,
    ) {
        self.automation_visible_tracks.insert(lane.track_id);
        self.open_automation_editor(lane.id, lane.curve.clone());
    }
}

fn automation_target_label(target: AutomationTarget) -> String {
    match target {
        AutomationTarget::Track { param, .. } => param.label().to_owned(),
        AutomationTarget::Device { .. } => "Device parameter".into(),
    }
}
