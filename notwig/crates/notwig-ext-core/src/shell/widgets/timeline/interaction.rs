#![allow(dead_code)]

//! Snapping and trim helpers shared by editor regions.

use notwig_core::edit::Edge;
use notwig_core::{RangeMus, TimeMus};

#[must_use]
pub(crate) fn snapped_start(
    absolute_anchor: TimeMus,
    delta: f64,
    grid: TimeMus,
    bypass: bool,
) -> TimeMus {
    if bypass {
        return absolute_anchor + crate::shell::widgets::beats_to_time(delta);
    }
    let grid = grid.as_f64().max(f64::EPSILON);
    let beats = (absolute_anchor.as_f64() + delta) / grid;
    crate::shell::widgets::beats_to_time(beats.round() * grid)
}

#[must_use]
pub(crate) fn snapped_shift(
    absolute_anchor: TimeMus,
    delta: f64,
    grid: TimeMus,
    bypass: bool,
) -> TimeMus {
    snapped_start(absolute_anchor, delta, grid, bypass) - absolute_anchor
}

#[must_use]
pub(crate) fn trim_range(
    origin: RangeMus,
    edge: Edge,
    delta: f64,
    grid: TimeMus,
    bypass: bool,
    min_len: TimeMus,
) -> RangeMus {
    match edge {
        Edge::Start => {
            let start = snapped_start(origin.start, delta, grid, bypass)
                .min(origin.end - min_len)
                .max(TimeMus::zero());
            RangeMus::new(start, origin.end).unwrap_or(origin)
        }
        Edge::End => {
            let end = snapped_start(origin.end, delta, grid, bypass).max(origin.start + min_len);
            RangeMus::new(origin.start, end).unwrap_or(origin)
        }
    }
}
