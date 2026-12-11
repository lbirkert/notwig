pub(crate) mod brand;
pub(crate) mod drop_target;
pub(crate) mod icons;
pub(crate) mod theme;
pub(crate) mod timeline;

pub(crate) use crate::{area, line_editor, timeline_grid};
pub(crate) use notwig_core::beats_to_time;
pub use notwig_core::{
    SNAP_LEVELS, SnapLevel, SnapSettings, adaptive_step, snap_step_label, snap_time,
};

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

#[doc(hidden)]
pub mod test_api {
    pub use super::brand::test_api as brand;
}
