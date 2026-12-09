use notwig_core::TimeMus;

pub use notwig_contracts::TimelineGrid;

pub(crate) fn line_indices(start: f64, end: f64, step: f64) -> std::ops::RangeInclusive<i64> {
    let step = step.max(1e-9);
    let first = (start / step).floor() as i64;
    let last = (end / step).ceil() as i64 + 1;
    first..=last
}

pub(crate) fn aligned(beat: f64, step: f64) -> bool {
    if step <= 0.0 {
        return true;
    }
    let ratio = beat / step;
    (ratio - ratio.round()).abs() < 1e-6
}

fn positive_length(value: TimeMus, fallback: TimeMus) -> TimeMus {
    if value > TimeMus::zero() {
        value
    } else {
        fallback
    }
}

pub(crate) fn grid_color(color: egui::Color32, snap_enabled: bool) -> egui::Color32 {
    if snap_enabled {
        color
    } else {
        color.gamma_multiply(0.55)
    }
}
