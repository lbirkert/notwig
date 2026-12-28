pub use notwig_ext_core::notwig_ui::waveform::{
    AudioWaveform, WaveformCache, WaveformGain, draw_waveform, test_api,
};

use egui::Rect;
use notwig_core::{AudioWaveformColumn, TimeMus};

#[allow(clippy::too_many_arguments)]
pub fn fill_waveform_columns(
    result: &mut [AudioWaveformColumn],
    waveform: &AudioWaveform,
    timeline: crate::widgets::timeline_grid::TimelineGrid,
    lanes: Rect,
    start: TimeMus,
    duration: TimeMus,
    source_start: u64,
    source_end: u64,
    gain: Option<WaveformGain<'_>>,
) {
    if duration <= TimeMus::zero() || source_end <= source_start {
        return;
    }
    let x1 = timeline.x_for_beat(start, lanes.left());
    let x2 = timeline.x_for_beat(start + duration, lanes.left());
    if x2 <= x1 {
        return;
    }
    let x1 = x1.max(lanes.left());
    let x2 = x2.min(lanes.right());
    if x2 <= x1 {
        return;
    }
    let left_column = ((x1 - lanes.left()).floor() as usize).min(result.len());
    let right_column = ((x2 - lanes.left()).ceil() as usize).min(result.len());
    if right_column <= left_column {
        return;
    }
    let fraction = |x: f32| ((x - lanes.left()) / lanes.width().max(1.0)).clamp(0.0, 1.0);
    let f1 = fraction(x1);
    let f2 = fraction(x2);
    let span = f2 - f1;
    if span <= 0.0 {
        return;
    }
    let sub_start = source_start as f64 + f64::from(f1) * (source_end - source_start) as f64;
    let sub_end = source_start as f64 + f64::from(f2) * (source_end - source_start) as f64;
    let peaks = waveform.column_peaks(
        sub_start.round().max(0.0) as u64,
        sub_end.round().max(0.0) as u64,
        right_column - left_column,
    );
    let peak_span = (sub_end - sub_start).max(f64::EPSILON);
    for (index, peak) in peaks.into_iter().enumerate() {
        let center = sub_start
            + (index as f64 + 0.5) / f64::from((right_column - left_column) as u32) * peak_span;
        let (min, max) = match &gain {
            Some(gain) => (
                peak.min * gain.gain_at_frame(source_start, center),
                peak.max * gain.gain_at_frame(source_start, center),
            ),
            None => (peak.min, peak.max),
        };
        let column = &mut result[left_column + index];
        if min.abs() > column.min.abs() {
            column.min = min;
        }
        if max.abs() > column.max.abs() {
            column.max = max;
        }
    }
}
