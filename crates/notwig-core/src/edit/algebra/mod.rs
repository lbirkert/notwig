mod delete;
mod materialize;
mod move_ops;
mod paste;
mod trim;

pub use delete::{cut, delete, split};
pub use materialize::{copy, materialize};
pub use move_ops::{ObjectMove, move_selection, relocate_objects};
pub use paste::{duplicate, paste};
pub use trim::{Edge, trim_container, trim_object, trim_selection};

use crate::edit::EditModel;
use crate::time::TimeMus;

/// Intersects the hard bounds of `lanes`.
///
/// The returned start is the latest lane start; the end is the earliest finite
/// lane end. An empty iterator yields `(None, None)`.
pub(super) fn lane_bounds_intersection<M: EditModel>(
    model: &M,
    lanes: impl IntoIterator<Item = M::Lane>,
) -> (Option<TimeMus>, Option<TimeMus>) {
    let mut lo: Option<TimeMus> = None;
    let mut hi: Option<TimeMus> = None;
    for lane in lanes {
        let bounds = model.lane_bounds(lane);
        lo = Some(lo.map_or(bounds.start, |value| value.max(bounds.start)));
        if let Some(end) = bounds.end {
            hi = Some(hi.map_or(end, |value| value.min(end)));
        }
    }
    (lo, hi)
}
