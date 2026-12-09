use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind};
use notwig_contracts::palette;
use notwig_contracts::{DeviceMeterSnapshot, egui};

/// Number of frames retained by [`History`].
pub const HISTORY_LEN: usize = 128;

/// Lowest level, in dBFS, shown by meters and history.
pub const METER_MIN_DB: f32 = -60.0;

const GRAPH_MIN_DB: f32 = METER_MIN_DB;
const GRAPH_MAX_DB: f32 = 0.0;

fn signal_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(96, 224, 184, 56)
}

const SIGNAL_STROKE: Color32 = Color32::from_rgb(96, 224, 184);

fn threshold_glow() -> Color32 {
    Color32::from_rgba_unmultiplied(86, 156, 255, 80)
}

const THRESHOLD_STROKE: Color32 = Color32::from_rgb(86, 156, 255);

fn gain_stroke() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 190, 90, 220)
}

fn gain_glow() -> Color32 {
    Color32::from_rgba_unmultiplied(255, 158, 48, 70)
}

/// One meter history sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HistorySample {
    /// Peak level in dBFS.
    pub level_db: f32,
    /// Gain change in dB.
    pub gain_db: f32,
}

impl Default for HistorySample {
    fn default() -> Self {
        Self {
            level_db: GRAPH_MIN_DB,
            gain_db: 0.0,
        }
    }
}

/// Fixed-size ring of recent peak and gain values.
#[derive(Debug, Clone)]
pub struct History {
    samples: [HistorySample; HISTORY_LEN],
    next: usize,
    len: usize,
}

impl Default for History {
    fn default() -> Self {
        Self {
            samples: [HistorySample::default(); HISTORY_LEN],
            next: 0,
            len: 0,
        }
    }
}

impl History {
    /// Creates an empty history.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a sample, evicting the oldest when full.
    pub fn push(&mut self, sample: HistorySample) {
        self.samples[self.next] = sample;
        self.next = (self.next + 1) % HISTORY_LEN;
        self.len = (self.len + 1).min(HISTORY_LEN);
    }

    /// Returns the number of retained samples.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Iterates oldest to newest.
    pub fn iter(&self) -> impl Iterator<Item = HistorySample> + '_ {
        let start = (self.next + HISTORY_LEN - self.len) % HISTORY_LEN;
        (0..self.len).map(move |index| self.samples[(start + index) % HISTORY_LEN])
    }
}

/// How the threshold line is drawn across the history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdCurve {
    /// A flat line at the configured threshold.
    Fixed,
    /// The threshold shifted down by the gain reduction at each point.
    FollowGain,
}

/// Converts a linear amplitude to dBFS with a -120 dB floor.
#[must_use]
pub fn linear_to_db(value: f32) -> f32 {
    20.0 * value.max(1e-6).log10()
}

/// Rises instantly to a new peak and falls by `decay_db` per frame otherwise.
#[must_use]
pub fn follow_peak(current_db: f32, target_db: f32, decay_db: f32) -> f32 {
    if target_db >= current_db {
        target_db
    } else {
        (current_db - decay_db).max(METER_MIN_DB)
    }
}

/// Ballistic stereo meter with a peak-history ring.
///
/// Shared by the dynamics devices that display input level, gain reduction, and
/// a threshold-following history graph.
#[derive(Debug, Clone)]
pub struct MeterHistory {
    /// Recent peak and gain samples.
    pub history: History,
    /// Decaying input peak level in dBFS.
    pub level_db: f32,
    /// Decaying output peak for the left channel in dBFS.
    pub left_db: f32,
    /// Decaying output peak for the right channel in dBFS.
    pub right_db: f32,
    /// Peak-hold value in dBFS.
    pub peak_db: f32,
    /// Current gain change in dB.
    pub gain_reduction_db: f32,
    last_meter_time: f64,
    last_history_time: f64,
}

impl Default for MeterHistory {
    fn default() -> Self {
        Self {
            history: History::new(),
            level_db: METER_MIN_DB,
            left_db: METER_MIN_DB,
            right_db: METER_MIN_DB,
            peak_db: METER_MIN_DB,
            gain_reduction_db: 0.0,
            last_meter_time: 0.0,
            last_history_time: -1.0,
        }
    }
}

impl MeterHistory {
    /// Creates a meter at the minimum level with an empty history.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the history and resets all ballistics.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Advances the meter ballistics and appends a history frame at 60 Hz.
    pub fn update(&mut self, meter: DeviceMeterSnapshot, now: f64) {
        let dt = if self.last_meter_time > 0.0 {
            (now - self.last_meter_time).clamp(1.0 / 240.0, 0.25) as f32
        } else {
            1.0 / 60.0
        };
        self.last_meter_time = now;
        let input_peak = meter.input_peak_l.max(meter.input_peak_r);
        let output_peak = meter.output_peak_l.max(meter.output_peak_r);
        let level_db = follow_peak(self.level_db, linear_to_db(input_peak), 48.0 * dt);
        self.level_db = level_db;
        let gain_db = if input_peak > 1e-6 {
            linear_to_db((output_peak / input_peak).clamp(0.0, 1.0))
        } else {
            self.gain_reduction_db
        };
        self.gain_reduction_db = gain_db;

        self.left_db = follow_peak(self.left_db, linear_to_db(meter.output_peak_l), 48.0 * dt);
        self.right_db = follow_peak(self.right_db, linear_to_db(meter.output_peak_r), 48.0 * dt);
        let peak_db = self.left_db.max(self.right_db);
        if peak_db >= self.peak_db {
            self.peak_db = peak_db;
        } else {
            self.peak_db = (self.peak_db - 15.0 * dt).max(METER_MIN_DB);
        }

        if self.last_history_time < 0.0 || now - self.last_history_time >= 1.0 / 60.0 {
            self.history.push(HistorySample { level_db, gain_db });
            self.last_history_time = now;
        }
    }
}

/// Stereo peak-hold meter in linear amplitude.
#[derive(Debug, Clone, Copy, Default)]
pub struct PeakMeter {
    /// Left output peak.
    pub left: f32,
    /// Right output peak.
    pub right: f32,
    /// Peak-hold value.
    pub peak: f32,
}

impl PeakMeter {
    /// Clears the held peak and both channels.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Tracks a new output peak with a fixed release per frame.
    pub fn update(&mut self, meter: DeviceMeterSnapshot) {
        self.left = meter.output_peak_l;
        self.right = meter.output_peak_r;
        let peak = self.left.max(self.right);
        if peak >= self.peak {
            self.peak = peak;
        } else {
            self.peak = (self.peak - 0.02).max(0.0);
        }
    }
}

/// Paints a peak-history graph with a threshold overlay and optional gain line.
pub fn paint_history_graph(
    painter: &egui::Painter,
    rect: Rect,
    history: &History,
    threshold_db: f32,
    curve: ThresholdCurve,
    show_gain: bool,
) {
    let graph = rect.shrink(1.0);
    painter.rect_filled(rect, CornerRadius::same(4), palette::PANEL);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, palette::GRID),
        StrokeKind::Inside,
    );

    for db in [-48.0, -36.0, -24.0, -12.0] {
        let y = db_to_y(graph, db);
        painter.line_segment(
            [egui::pos2(graph.min.x, y), egui::pos2(graph.max.x, y)],
            Stroke::new(1.0_f32, palette::GRID),
        );
    }

    let mut samples = [HistorySample::default(); HISTORY_LEN];
    let offset = HISTORY_LEN - history.len();
    for (index, sample) in history.iter().enumerate() {
        samples[offset + index] = sample;
    }

    let step = graph.width() / (HISTORY_LEN - 1) as f32;
    let x_at = |slot: usize| graph.min.x + slot as f32 * step;

    let peak: Vec<egui::Pos2> = samples
        .iter()
        .enumerate()
        .map(|(index, sample)| egui::pos2(x_at(index), db_to_y(graph, sample.level_db)))
        .collect();
    for (index, point) in peak.iter().enumerate() {
        let left = if index == 0 {
            graph.min.x
        } else {
            f32::midpoint(x_at(index - 1), x_at(index))
        };
        let right = if index + 1 == peak.len() {
            graph.max.x
        } else {
            f32::midpoint(x_at(index), x_at(index + 1))
        };
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(left, point.y), egui::pos2(right, graph.max.y)),
            CornerRadius::ZERO,
            signal_fill(),
        );
    }
    painter.add(egui::Shape::line(peak, Stroke::new(1.5_f32, SIGNAL_STROKE)));

    let threshold: Vec<egui::Pos2> = samples
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let db = match curve {
                ThresholdCurve::Fixed => threshold_db,
                ThresholdCurve::FollowGain => threshold_db + sample.gain_db,
            };
            egui::pos2(x_at(index), db_to_y(graph, db))
        })
        .collect();
    painter.add(egui::Shape::line(
        threshold.clone(),
        Stroke::new(4.0_f32, threshold_glow()),
    ));
    painter.add(egui::Shape::line(
        threshold,
        Stroke::new(1.5_f32, THRESHOLD_STROKE),
    ));

    if show_gain {
        let gain: Vec<egui::Pos2> = samples
            .iter()
            .enumerate()
            .map(|(index, sample)| egui::pos2(x_at(index), db_to_y(graph, sample.gain_db)))
            .collect();
        painter.add(egui::Shape::line(
            gain.clone(),
            Stroke::new(3.0_f32, gain_glow()),
        ));
        painter.add(egui::Shape::line(
            gain,
            Stroke::new(1.25_f32, gain_stroke()),
        ));
    }
}

fn db_to_y(rect: Rect, db: f32) -> f32 {
    let norm = ((db - GRAPH_MIN_DB) / (GRAPH_MAX_DB - GRAPH_MIN_DB)).clamp(0.0, 1.0);
    rect.max.y - rect.height() * norm
}
