use egui::epaint::{Vertex, WHITE_UV};
use egui::{Color32, Mesh, Painter, Rect, Shape, Stroke, pos2};
use notwig_core::{AudioWaveformColumn, Curve, TempoMap, TimeMus};

pub use notwig_ext_core::waveform::{AudioWaveform, WaveformCache, WaveformGain};

/// The far renderer switches from the filled sample graph to positive/negative
/// peak lines above this many samples per pixel.
const FAR_SAMPLES_PER_PIXEL: f64 = 4_096.0;
/// Close rendering queries two spans per screen pixel for a little more detail.
const CLOSE_SPANS_PER_PIXEL: f32 = 2.0;
const WAVEFORM: Color32 = Color32::BLACK;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaveformMode {
    SampleGraph,
    FarLines,
}

fn waveform_mode(samples_per_pixel: f64) -> WaveformMode {
    if samples_per_pixel <= FAR_SAMPLES_PER_PIXEL {
        WaveformMode::SampleGraph
    } else {
        WaveformMode::FarLines
    }
}

pub fn draw_waveform(
    painter: &Painter,
    full_rect: Rect,
    clip_rect: Rect,
    waveform: &AudioWaveform,
    source_start: u64,
    source_end: u64,
    gain: Option<&WaveformGain<'_>>,
) {
    if waveform.frame_count() == 0 {
        return;
    }
    let clip_rect = clip_rect.intersect(painter.clip_rect());
    let Some((rect, start, end)) = waveform_region(
        full_rect,
        clip_rect,
        waveform.frame_count(),
        source_start,
        source_end,
    ) else {
        return;
    };
    let samples_per_pixel = (end - start) / f64::from(rect.width().max(1.0));
    let painter = painter.with_clip_rect(rect);
    match waveform_mode(samples_per_pixel) {
        WaveformMode::SampleGraph => {
            draw_sample_graph(&painter, rect, waveform, start, end, source_start, gain);
        }
        WaveformMode::FarLines => {
            draw_far_lines(&painter, rect, waveform, start, end, source_start, gain);
        }
    }
    draw_zero_line(&painter, rect);
}

fn draw_zero_line(painter: &Painter, rect: Rect) {
    let y = rect.center().y;
    painter.add(Shape::line(
        vec![pos2(rect.left(), y), pos2(rect.right(), y)],
        Stroke::new(1.0_f32, WAVEFORM),
    ));
}

#[allow(clippy::too_many_arguments)]
fn draw_far_lines(
    painter: &Painter,
    rect: Rect,
    waveform: &AudioWaveform,
    start: f64,
    end: f64,
    source_start: u64,
    gain: Option<&WaveformGain<'_>>,
) {
    let span = end - start;
    if span <= 0.0 {
        return;
    }
    let columns = rect.width().ceil().max(2.0) as usize;
    let step = rect.width() / columns as f32;
    let center = rect.center().y;
    let half = rect.height() * 0.42;
    let mut mesh = Mesh::default();
    mesh.reserve_vertices(columns * 8);
    mesh.reserve_triangles(columns * 4);
    for column in 0..columns {
        let x0 = rect.left() + column as f32 * step;
        let x1 = if column + 1 == columns {
            rect.right()
        } else {
            x0 + step
        };
        let t0 = (x0 - rect.left()) / rect.width();
        let t1 = (x1 - rect.left()) / rect.width();
        let (mut min, mut max) =
            waveform.range_peak(start + f64::from(t0) * span, start + f64::from(t1) * span);
        if let Some(gain) = gain {
            let frame = start + f64::from(f32::midpoint(t0, t1)) * span;
            let scale = gain.gain_at_frame(source_start, frame);
            min *= scale;
            max *= scale;
        }
        let x = f32::midpoint(x0, x1);
        let positive = center - max.max(0.0).clamp(-1.0, 1.0) * half;
        let negative = center - min.min(0.0).clamp(-1.0, 1.0) * half;
        push_vertical_line(&mut mesh, x, center, positive, WAVEFORM);
        push_vertical_line(&mut mesh, x, center, negative, WAVEFORM);
    }
    if !mesh.is_empty() {
        painter.add(Shape::mesh(mesh));
    }
}

fn push_vertical_line(mesh: &mut Mesh, x: f32, from: f32, to: f32, color: Color32) {
    let (top, bottom) = if from <= to { (from, to) } else { (to, from) };
    if bottom - top < 0.5 {
        return;
    }
    let left = x - 0.5;
    let right = x + 0.5;
    let base = mesh.vertices.len() as u32;
    for pos in [
        pos2(left, top),
        pos2(right, top),
        pos2(right, bottom),
        pos2(left, bottom),
    ] {
        mesh.vertices.push(Vertex {
            pos,
            uv: WHITE_UV,
            color,
        });
    }
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

#[allow(clippy::too_many_arguments)]
fn draw_sample_graph(
    painter: &Painter,
    rect: Rect,
    waveform: &AudioWaveform,
    start: f64,
    end: f64,
    source_start: u64,
    gain: Option<&WaveformGain<'_>>,
) {
    let frames = waveform.frame_count();
    let span = end - start;
    if span <= 0.0 {
        return;
    }
    let first = (start.floor().max(0.0) as u64).min(frames - 1);
    let last = (end.ceil().max(0.0) as u64).min(frames - 1).max(first);
    if last <= first {
        return;
    }
    let center = rect.center().y;
    let half = rect.height() * 0.42;
    let samples_per_pixel = span / f64::from(rect.width().max(1.0));
    let mut points = Vec::new();
    if samples_per_pixel < f64::from(CLOSE_SPANS_PER_PIXEL) {
        let mut frame = first;
        loop {
            let mut value = waveform.sample(frame);
            if let Some(gain) = gain {
                value *= gain.gain_at_frame(source_start, frame as f64);
            }
            let x = rect.left() + ((frame as f64 - start) / span) as f32 * rect.width();
            points.push(pos2(x, center - value.clamp(-1.0, 1.0) * half));
            if frame >= last {
                break;
            }
            frame += 1;
        }
    } else {
        let columns = (rect.width() * CLOSE_SPANS_PER_PIXEL).ceil().max(1.0) as usize;
        let step = rect.width() / columns as f32;
        points.reserve(columns);
        for column in 0..columns {
            let x0 = rect.left() + column as f32 * step;
            let x1 = if column + 1 == columns {
                rect.right()
            } else {
                x0 + step
            };
            let t0 = (x0 - rect.left()) / rect.width();
            let t1 = (x1 - rect.left()) / rect.width();
            let (mut min, mut max) =
                waveform.range_peak(start + f64::from(t0) * span, start + f64::from(t1) * span);
            if let Some(gain) = gain {
                let frame = start + f64::from(f32::midpoint(t0, t1)) * span;
                let scale = gain.gain_at_frame(source_start, frame);
                min *= scale;
                max *= scale;
            }
            let value = if max.abs() >= min.abs() { max } else { min };
            points.push(pos2(
                f32::midpoint(x0, x1),
                center - value.clamp(-1.0, 1.0) * half,
            ));
        }
    }
    crate::widgets::area::fill_polyline_area(painter, &points, center, WAVEFORM);
}

pub(crate) fn waveform_region(
    full_rect: Rect,
    clip_rect: Rect,
    asset_samples: u64,
    source_start: u64,
    source_end: u64,
) -> Option<(Rect, f64, f64)> {
    if full_rect.width() <= 0.0 || source_end <= source_start {
        return None;
    }
    let visible = full_rect.intersect(clip_rect);
    if visible.width() < 1.0 {
        return None;
    }
    let to_source = |x: f32| {
        let t = f64::from(((x - full_rect.left()) / full_rect.width()).clamp(0.0, 1.0));
        source_start as f64 + t * (source_end - source_start) as f64
    };
    let visible_start = to_source(visible.left());
    let visible_end = to_source(visible.right());
    let span = visible_end - visible_start;
    if span <= 0.0 {
        return None;
    }
    let available_start = visible_start.clamp(0.0, asset_samples as f64);
    let available_end = visible_end.clamp(0.0, asset_samples as f64);
    if available_end <= available_start {
        return None;
    }
    let u0 = ((available_start - visible_start) / span) as f32;
    let u1 = ((available_end - visible_start) / span) as f32;
    let rect = Rect::from_min_max(
        egui::pos2(visible.left() + u0 * visible.width(), visible.top()),
        egui::pos2(visible.left() + u1 * visible.width(), visible.bottom()),
    );
    Some((rect, available_start, available_end))
}

#[doc(hidden)]
pub mod test_api {
    pub use notwig_ext_core::waveform::test_api::{peak_level_blocks, range_peak, sample};

    #[allow(clippy::wildcard_imports)]
    use super::*;

    pub fn uses_far_lines(samples_per_pixel: f64) -> bool {
        super::waveform_mode(samples_per_pixel) == super::WaveformMode::FarLines
    }

    pub fn waveform_region(
        full_rect: Rect,
        clip_rect: Rect,
        asset_samples: u64,
        source_start: u64,
        source_end: u64,
    ) -> Option<(Rect, f64, f64)> {
        super::waveform_region(
            full_rect,
            clip_rect,
            asset_samples,
            source_start,
            source_end,
        )
    }

    pub fn draw_waveform_with_gain(
        painter: &Painter,
        full_rect: Rect,
        clip_rect: Rect,
        waveform: &AudioWaveform,
        source_start: u64,
        source_end: u64,
        curve: &Curve,
        map: TempoMap,
        local_start: TimeMus,
    ) {
        let gain = WaveformGain {
            curve,
            map,
            local_start,
        };
        super::draw_waveform(
            painter,
            full_rect,
            clip_rect,
            waveform,
            source_start,
            source_end,
            Some(&gain),
        );
    }

    pub fn draw_waveform(
        painter: &Painter,
        full_rect: Rect,
        clip_rect: Rect,
        waveform: &AudioWaveform,
        source_start: u64,
        source_end: u64,
    ) {
        super::draw_waveform(
            painter,
            full_rect,
            clip_rect,
            waveform,
            source_start,
            source_end,
            None,
        );
    }
}

/// Fills waveform columns for a visible time span.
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
