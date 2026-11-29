use std::time::Duration;

use egui::{Align2, FontId, Sense, Vec2};
use notwig_core::dsp::{DeviceSpec, DeviceUiSpec, ParamSpec, Unit};
use notwig_core::{DeviceKind, ParamId, SchemaVersion};
use notwig_ext_api::{DeviceExtension, DeviceMeterSnapshot, egui, panel_frame};
use notwig_ui::{draw_stereo_meter_with_peak, knob, palette, section};
use uuid::Uuid;

use crate::dynamics::{MeterHistory, ThresholdCurve, paint_history_graph};
use crate::ui::knob_label;
use crate::util::{db_to_gain, stereo_audio_ports, time_coeff};

/// Device type id for the stock limiter.
pub const TYPE_ID: &str = "notwig.ext.devices.limiter";

/// Fixed lookahead in samples (~1.33 ms at 48 kHz).
pub const LOOKAHEAD_SAMPLES: u32 = 64;

const THRESHOLD_UUID: u128 = 0x4c49_4d49_5445_5200_0000_0000_0000_0001;
const RELEASE_UUID: u128 = 0x4c49_4d49_5445_5200_0000_0000_0000_0002;

const DEFAULT_THRESHOLD_DB: f64 = -6.0;
const DEFAULT_RELEASE_SECONDS: f64 = 0.1;

const MIN_THRESHOLD_DB: f64 = -24.0;
const MAX_THRESHOLD_DB: f64 = 0.0;
const MIN_RELEASE_SECONDS: f64 = 0.01;
const MAX_RELEASE_SECONDS: f64 = 0.5;

/// Returns the threshold parameter id.
#[must_use]
pub fn threshold_id() -> ParamId {
    ParamId::from_uuid(Uuid::from_u128(THRESHOLD_UUID))
}

/// Returns the release parameter id.
#[must_use]
pub fn release_id() -> ParamId {
    ParamId::from_uuid(Uuid::from_u128(RELEASE_UUID))
}

fn threshold_norm(value_db: f64) -> f32 {
    ((value_db - MIN_THRESHOLD_DB) / (MAX_THRESHOLD_DB - MIN_THRESHOLD_DB)) as f32
}

fn release_norm(seconds: f64) -> f32 {
    ((seconds - MIN_RELEASE_SECONDS) / (MAX_RELEASE_SECONDS - MIN_RELEASE_SECONDS)) as f32
}

/// Stock lookahead limiter device.
#[derive(Debug, Clone, notwig_ext_api::ExtensionCall)]
#[extension_call(DeviceExtension)]
pub struct LimiterDevice {
    sample_rate: f64,
    channels: usize,
    threshold_db: f64,
    threshold: f32,
    release_seconds: f64,
    release_coeff: f32,
    gain: f32,
    lookahead: usize,
    delay: Vec<f32>,
    delay_pos: usize,
    gain_history: Vec<f32>,
    gain_pos: usize,
    meter: MeterHistory,
}

impl Default for LimiterDevice {
    fn default() -> Self {
        let mut limiter = Self {
            sample_rate: 48_000.0,
            channels: 2,
            threshold_db: DEFAULT_THRESHOLD_DB,
            threshold: 0.0,
            release_seconds: DEFAULT_RELEASE_SECONDS,
            release_coeff: 0.0,
            gain: 1.0,
            lookahead: LOOKAHEAD_SAMPLES as usize,
            delay: Vec::new(),
            delay_pos: 0,
            gain_history: Vec::new(),
            gain_pos: 0,
            meter: MeterHistory::new(),
        };
        limiter.update_threshold();
        limiter.update_release();
        limiter
    }
}

impl LimiterDevice {
    fn update_threshold(&mut self) {
        self.threshold = db_to_gain(self.threshold_db);
    }

    fn update_release(&mut self) {
        self.release_coeff = time_coeff(self.release_seconds, self.sample_rate).clamp(0.0, 1.0);
    }
}

impl DeviceExtension for LimiterDevice {
    fn new() -> Self {
        Self::default()
    }

    fn spec() -> DeviceSpec {
        DeviceSpec {
            type_id: TYPE_ID.into(),
            version: SchemaVersion::V0,
            kind: DeviceKind::AudioFx,
            ports: stereo_audio_ports(),
            params: vec![
                ParamSpec::continuous(
                    threshold_id(),
                    "Threshold",
                    Unit::Decibels,
                    MIN_THRESHOLD_DB,
                    MAX_THRESHOLD_DB,
                    DEFAULT_THRESHOLD_DB,
                ),
                ParamSpec::continuous(
                    release_id(),
                    "Release",
                    Unit::Seconds,
                    MIN_RELEASE_SECONDS,
                    MAX_RELEASE_SECONDS,
                    DEFAULT_RELEASE_SECONDS,
                ),
            ],
            latency_samples: LOOKAHEAD_SAMPLES,
            name: "Limiter".into(),
            vendor: "Notwig".into(),
            ui: DeviceUiSpec::custom(format!("ext:{TYPE_ID}"), Some(240.0)),
            container: None,
        }
    }

    fn draw(&mut self, ui: &mut egui::Ui, meter: DeviceMeterSnapshot) {
        let now = ui.input(|input| input.time);
        self.meter.update(meter, now);
        section(ui, "Limiter");

        let width = ui.available_width();
        let meter_width = 40.0;
        let graph_height = 116.0;
        ui.horizontal(|ui| {
            let graph_width = (width - meter_width - 6.0).max(60.0);
            let (graph_rect, _) =
                ui.allocate_exact_size(Vec2::new(graph_width, graph_height), Sense::hover());
            paint_history_graph(
                ui.painter(),
                graph_rect,
                &self.meter.history,
                self.threshold_db as f32,
                ThresholdCurve::FollowGain,
                true,
            );
            ui.painter().with_clip_rect(graph_rect).text(
                graph_rect.min + egui::vec2(6.0, 5.0),
                Align2::LEFT_TOP,
                format!("GR {:.1} dB", self.meter.gain_reduction_db),
                FontId::monospace(9.0),
                palette::TEXT_MUTED,
            );

            let (meter_rect, _) =
                ui.allocate_exact_size(Vec2::new(meter_width, graph_height), Sense::hover());
            let to_linear = |db: f32| 10.0_f32.powf(db / 20.0);
            draw_stereo_meter_with_peak(
                ui.painter(),
                meter_rect,
                to_linear(self.meter.left_db),
                to_linear(self.meter.right_db),
                Some(to_linear(self.meter.peak_db)),
            );
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let knob_width = 78.0;
            let knob_height = 58.0;

            let (threshold_rect, _) =
                ui.allocate_exact_size(Vec2::new(knob_width, knob_height), Sense::hover());
            if let Some(norm) = knob(
                ui,
                ui.make_persistent_id(("ext-limiter", "threshold")),
                threshold_rect,
                threshold_norm(self.threshold_db),
                threshold_norm(DEFAULT_THRESHOLD_DB),
                true,
                "Threshold",
            ) {
                self.threshold_db =
                    MIN_THRESHOLD_DB + f64::from(norm) * (MAX_THRESHOLD_DB - MIN_THRESHOLD_DB);
                self.update_threshold();
                panel_frame::set_param_normalized(ui, threshold_id(), norm);
            }
            knob_label(ui, threshold_rect, "Threshold");

            let (release_rect, _) =
                ui.allocate_exact_size(Vec2::new(knob_width, knob_height), Sense::hover());
            if let Some(norm) = knob(
                ui,
                ui.make_persistent_id(("ext-limiter", "release")),
                release_rect,
                release_norm(self.release_seconds),
                release_norm(DEFAULT_RELEASE_SECONDS),
                false,
                "Release",
            ) {
                self.release_seconds = MIN_RELEASE_SECONDS
                    + f64::from(norm) * (MAX_RELEASE_SECONDS - MIN_RELEASE_SECONDS);
                self.update_release();
                panel_frame::set_param_normalized(ui, release_id(), norm);
            }
            knob_label(ui, release_rect, "Release");
        });

        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }

    fn prepare(&mut self, sample_rate: u32, channels: u16) {
        self.sample_rate = f64::from(sample_rate.max(1));
        self.channels = usize::from(channels.max(1));
        self.gain = 1.0;
        self.lookahead = LOOKAHEAD_SAMPLES as usize;
        self.delay = vec![0.0; self.lookahead * self.channels];
        self.delay_pos = 0;
        self.gain_history = vec![1.0; self.lookahead + 1];
        self.gain_pos = 0;
        self.update_release();
        self.meter.reset();
    }

    fn set_param(&mut self, param_id: ParamId, value: f64) -> bool {
        if param_id == threshold_id() {
            self.threshold_db = value.clamp(MIN_THRESHOLD_DB, MAX_THRESHOLD_DB);
            self.update_threshold();
            true
        } else if param_id == release_id() {
            self.release_seconds = value.clamp(MIN_RELEASE_SECONDS, MAX_RELEASE_SECONDS);
            self.update_release();
            true
        } else {
            false
        }
    }

    fn process(&mut self, samples: &mut [f32]) {
        let channels = self.channels.max(1);
        let lookahead = self.lookahead;
        if lookahead == 0
            || self.delay.len() < lookahead * channels
            || self.gain_history.len() < lookahead + 1
        {
            return;
        }
        let threshold = self.threshold;
        let release_coeff = self.release_coeff;
        let mut gain = self.gain;
        let mut delay_pos = self.delay_pos;
        let mut gain_pos = self.gain_pos;
        for frame in samples.chunks_mut(channels) {
            let peak = frame
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
            let target = if peak > threshold && peak > 0.0 {
                threshold / peak
            } else {
                1.0
            };

            // Hold the required gain for the full lookahead window so the
            // reduction is already active when the delayed peak arrives.
            self.gain_history[gain_pos] = target;
            gain_pos = (gain_pos + 1) % self.gain_history.len();
            let window_gain = self.gain_history.iter().copied().fold(1.0_f32, f32::min);
            if window_gain < gain {
                gain = window_gain;
            } else {
                gain += (window_gain - gain) * release_coeff;
            }

            for (channel, sample) in frame.iter_mut().enumerate() {
                let index = delay_pos * channels + channel;
                let delayed = self.delay[index];
                self.delay[index] = *sample;
                *sample = delayed * gain;
            }
            delay_pos = (delay_pos + 1) % lookahead;
        }
        self.gain = gain;
        self.delay_pos = delay_pos;
        self.gain_pos = gain_pos;
    }

    fn latency(&self) -> u32 {
        LOOKAHEAD_SAMPLES
    }
}
