mod draggable_number;

pub(crate) mod brand;
pub(crate) mod drop_target;
pub(crate) mod form;
pub(crate) mod icons;
pub(crate) mod theme;
pub(crate) mod timeline;

pub(crate) use crate::format::{format_db, format_param};
pub use crate::{SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, snap_step_label, snap_time};
pub(crate) use crate::{area, beats_to_time, curve_selection, line_editor, timeline_grid};
pub(crate) use draggable_number::draggable_number;
pub(crate) use notwig_ext_api::components::{
    DB_MAX, DB_MIN, draw_stereo_meter, knob, value_drag, volume_fader,
};

use egui::{Color32, Sense, Vec2};
use notwig_core::TimeMus;

/// Formats a beat position as `bar.beat.sixteenth` on the given meter grid.
pub fn format_beats(time: TimeMus, bar_length: TimeMus, beat_length: TimeMus) -> String {
    let beats = time.as_f64().max(0.0);
    let bar_len = bar_length.as_f64().max(f64::EPSILON);
    let beat_len = beat_length.as_f64().max(f64::EPSILON);
    let bar = (beats / bar_len).floor() as u64 + 1;
    let beat_in_bar = beats % bar_len;
    let beat = (beat_in_bar / beat_len).floor() as u64 + 1;
    let sub_beat = (beat_in_bar % beat_len) / beat_len;
    let sixteenth = (sub_beat * 4.0).floor() as u64 + 1;
    format!("{bar}.{beat}.{sixteenth}")
}

/// Draws a thin collapse handle and returns `true` when the pointer drags it
/// inward past the collapse threshold.
///
/// `vertical` selects a right-edge handle with horizontal drag; otherwise the
/// handle is horizontal with a downward drag. `id_salt` keeps independent
/// handles from sharing drag state.
pub fn collapse_handle(
    ui: &mut egui::Ui,
    size: Vec2,
    vertical: bool,
    id_salt: impl std::hash::Hash,
    tooltip: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let response = response.on_hover_text(tooltip);
    if response.hovered() || response.dragged() {
        ui.ctx().set_cursor_icon(if vertical {
            egui::CursorIcon::ResizeHorizontal
        } else {
            egui::CursorIcon::ResizeVertical
        });
    }
    let painter = ui.painter();
    if response.hovered() || response.dragged() {
        painter.rect_filled(rect, egui::CornerRadius::ZERO, Color32::from_white_alpha(8));
    }
    let color = if response.hovered() || response.dragged() {
        Color32::WHITE
    } else {
        Color32::from_rgb(106, 110, 122)
    };
    let center = rect.center();
    if vertical {
        painter.line_segment(
            [rect.right_top(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, color),
        );
    } else {
        painter.line_segment(
            [rect.left_top(), rect.right_top()],
            egui::Stroke::new(1.0_f32, color),
        );
    }
    let drag_id = ui.make_persistent_id(("collapse-handle-drag", &id_salt));
    if response.drag_started() {
        let origin = ui
            .input(|input| input.pointer.press_origin())
            .or_else(|| response.interact_pointer_pos())
            .unwrap_or(center);
        ui.data_mut(|data| data.insert_temp(drag_id, if vertical { origin.x } else { origin.y }));
    }
    if response.drag_stopped() {
        let start = ui.data(|data| data.get_temp::<f32>(drag_id));
        let end = ui.input(|input| input.pointer.hover_pos()).map_or(
            if vertical { center.x } else { center.y },
            |pos| {
                if vertical { pos.x } else { pos.y }
            },
        );
        if start.is_some_and(|start| {
            if vertical {
                start - end > 24.0
            } else {
                end - start > 24.0
            }
        }) {
            return true;
        }
    }
    false
}

#[doc(hidden)]
pub mod test_api {
    pub use super::brand::test_api as brand;
    pub use super::draggable_number::test_api as draggable_number;
}
