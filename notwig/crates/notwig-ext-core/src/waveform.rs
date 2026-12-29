use std::collections::BTreeMap;
use std::sync::Arc;

use notwig_core::{AssetId, AudioAssetBuffer, AudioWaveformColumn, Curve, Db, TempoMap, TimeMus};

pub type WaveformCache = BTreeMap<AssetId, AudioWaveform>;

/// The peak hierarchy starts with buckets of four samples and grows by 4x.
const FAR_BASE_BUCKET: u64 = 4;
/// Aim for a peak window of roughly a quarter pixel for panel column peaks.
const FAR_WINDOW_DIVISOR: f64 = 4.0;

/// Gain curve applied to the waveform for display.
#[derive(Clone, Copy)]
pub struct WaveformGain<'a> {
    pub curve: &'a Curve,
    pub map: TempoMap,
    /// Clip-local time at the first source frame passed to the renderer.
    pub local_start: TimeMus,
}

impl WaveformGain<'_> {
    fn gain_at(&self, source_start: u64, frame: u64) -> f32 {
        let delta = frame.saturating_sub(source_start);
        let local = self.local_start + self.map.samples_to_mus(delta);
        let db = self.curve.value_at(local, 0.0);
        Db(db as f32).to_gain().0
    }

    pub fn gain_at_frame(&self, source_start: u64, frame: f64) -> f32 {
        let frame = frame.round().max(0.0) as u64;
        self.gain_at(source_start, frame)
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AudioWaveform {
    audio: Arc<AudioAssetBuffer>,
    peak_levels: Arc<[PeakLevel]>,
}

#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct PeakLevel {
    bucket: u64,
    min: Vec<f32>,
    max: Vec<f32>,
}

impl AudioWaveform {
    #[must_use]
    pub fn new(audio: Arc<AudioAssetBuffer>) -> Self {
        let peak_levels = build_peak_levels(&audio);
        Self {
            audio,
            peak_levels: peak_levels.into(),
        }
    }

    #[must_use]
    pub fn from_samples(samples: impl Into<Vec<f32>>) -> Self {
        Self::new(Arc::new(AudioAssetBuffer {
            sample_rate: notwig_core::SampleRate::DEFAULT.value(),
            channels: 1,
            samples: samples.into(),
        }))
    }

    #[must_use]
    pub fn frame_count(&self) -> u64 {
        self.audio.frame_count()
    }

    #[must_use]
    pub fn sample(&self, frame: u64) -> f32 {
        if frame >= self.audio.frame_count() {
            return 0.0;
        }
        let channels = usize::from(self.audio.channels.max(1));
        let base = frame as usize * channels;
        let mut sum = 0.0_f32;
        for channel in 0..channels {
            sum += self
                .audio
                .samples
                .get(base + channel)
                .copied()
                .unwrap_or(0.0);
        }
        sum / channels as f32
    }

    fn far_level_for(&self, samples_per_pixel: f64) -> Option<&PeakLevel> {
        let target = (samples_per_pixel / FAR_WINDOW_DIVISOR).max(FAR_BASE_BUCKET as f64);
        let index = self
            .peak_levels
            .partition_point(|level| level.bucket as f64 <= target)
            .saturating_sub(1);
        self.peak_levels
            .get(index)
            .or_else(|| self.peak_levels.first())
    }

    /// Returns the exact positive and negative peaks in a fractional sample span.
    #[must_use]
    pub fn range_peak(&self, start: f64, end: f64) -> (f32, f32) {
        let frames = self.audio.frame_count();
        if frames == 0 {
            return (0.0, 0.0);
        }
        if end <= start {
            let sample = self.sample(start.max(0.0) as u64);
            return (sample, sample);
        }
        let first = (start.floor().max(0.0) as u64).min(frames - 1);
        let last = (end.ceil().max(0.0) as u64).clamp(first.saturating_add(1), frames);
        self.range_peak_frames(first, last)
    }

    /// Queries exact peaks by consuming the largest aligned 4^n buckets first,
    /// then progressively smaller buckets until the span is covered.
    #[must_use]
    pub fn range_peak_frames(&self, start: u64, end: u64) -> (f32, f32) {
        let frames = self.audio.frame_count();
        if frames == 0 {
            return (0.0, 0.0);
        }
        let mut position = start.min(frames);
        let end = end.min(frames);
        if position >= end {
            let sample = self.sample(position.min(frames - 1));
            return (sample, sample);
        }
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        while position < end {
            let remaining = end - position;
            let max_level = ((remaining.ilog2() / 2) as usize).min(self.peak_levels.len());
            let alignment = if position == 0 {
                usize::MAX
            } else {
                (position.trailing_zeros() / 2) as usize
            };
            let level_index = alignment.min(max_level);
            if level_index == 0 {
                let sample = self.sample(position);
                min = min.min(sample);
                max = max.max(sample);
                position += 1;
            } else {
                let level = &self.peak_levels[level_index - 1];
                let index = (position / level.bucket) as usize;
                if let (Some(&low), Some(&high)) = (level.min.get(index), level.max.get(index)) {
                    min = min.min(low);
                    max = max.max(high);
                }
                position = position.saturating_add(level.bucket);
            }
        }
        if min.is_finite() && max.is_finite() {
            (min, max)
        } else {
            (0.0, 0.0)
        }
    }

    /// Builds one min/max column per panel point for a source range.
    pub fn column_peaks(
        &self,
        source_start: u64,
        source_end: u64,
        columns: usize,
    ) -> Vec<AudioWaveformColumn> {
        let mut result = vec![AudioWaveformColumn::default(); columns];
        if columns == 0 || source_end <= source_start {
            return result;
        }
        let frames = self.frame_count();
        let start = source_start.min(frames);
        let end = source_end.min(frames).max(start);
        if end <= start {
            return result;
        }
        let samples_per_column = (end - start) as f64 / columns as f64;
        if samples_per_column >= FAR_BASE_BUCKET as f64 {
            let Some(level) = self.far_level_for(samples_per_column) else {
                return result;
            };
            let bucket = level.bucket;
            for (column, slot) in result.iter_mut().enumerate() {
                let column_start = start as f64 + column as f64 * samples_per_column;
                let column_end =
                    (start as f64 + (column + 1) as f64 * samples_per_column).min(end as f64);
                if column_end <= column_start {
                    continue;
                }
                let first = (column_start.floor() as u64 / bucket) as usize;
                let last = (((column_end.ceil() as u64).saturating_sub(1)) / bucket) as usize;
                let mut min = 0.0_f32;
                let mut max = 0.0_f32;
                let mut any = false;
                for index in first..=last {
                    let (Some(&low), Some(&high)) = (level.min.get(index), level.max.get(index))
                    else {
                        continue;
                    };
                    if any {
                        min = min.min(low);
                        max = max.max(high);
                    } else {
                        min = low;
                        max = high;
                        any = true;
                    }
                }
                if any {
                    *slot = AudioWaveformColumn {
                        min: min.clamp(-1.0, 1.0),
                        max: max.clamp(-1.0, 1.0),
                    };
                }
            }
        } else {
            for (column, slot) in result.iter_mut().enumerate() {
                let column_start = start + (column as f64 * samples_per_column).floor() as u64;
                let column_end = (start + ((column + 1) as f64 * samples_per_column).ceil() as u64)
                    .min(end)
                    .max(column_start.saturating_add(1))
                    .min(end);
                let mut min = 0.0_f32;
                let mut max = 0.0_f32;
                let mut any = false;
                for frame in column_start..column_end {
                    let value = self.sample(frame);
                    if any {
                        min = min.min(value);
                        max = max.max(value);
                    } else {
                        min = value;
                        max = value;
                        any = true;
                    }
                }
                if any {
                    *slot = AudioWaveformColumn {
                        min: min.clamp(-1.0, 1.0),
                        max: max.clamp(-1.0, 1.0),
                    };
                }
            }
        }
        result
    }
}

fn build_peak_levels(audio: &AudioAssetBuffer) -> Vec<PeakLevel> {
    let frames = audio.frame_count();
    if frames == 0 {
        return Vec::new();
    }
    let channels = usize::from(audio.channels.max(1));
    let count = frames.div_ceil(FAR_BASE_BUCKET) as usize;
    let mut min = vec![f32::INFINITY; count];
    let mut max = vec![f32::NEG_INFINITY; count];
    for frame in 0..frames {
        let base = frame as usize * channels;
        let mut sum = 0.0_f32;
        for channel in 0..channels {
            sum += audio.samples.get(base + channel).copied().unwrap_or(0.0);
        }
        let sample = sum / channels as f32;
        let bucket = (frame / FAR_BASE_BUCKET) as usize;
        min[bucket] = min[bucket].min(sample);
        max[bucket] = max[bucket].max(sample);
    }
    let mut bucket = FAR_BASE_BUCKET;
    let mut levels = Vec::new();
    loop {
        let next = (min.len() > 1).then(|| combine_peak_levels(&min, &max));
        levels.push(PeakLevel { bucket, min, max });
        let Some((next_min, next_max)) = next else {
            break;
        };
        min = next_min;
        max = next_max;
        bucket = bucket.saturating_mul(4);
    }
    levels
}

fn combine_peak_levels(min: &[f32], max: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let count = min.len().div_ceil(4);
    let mut next_min = vec![f32::INFINITY; count];
    let mut next_max = vec![f32::NEG_INFINITY; count];
    for (index, (low, high)) in min.iter().zip(max).enumerate() {
        let parent = index / 4;
        next_min[parent] = next_min[parent].min(*low);
        next_max[parent] = next_max[parent].max(*high);
    }
    (next_min, next_max)
}

#[doc(hidden)]
pub mod test_api {
    use super::AudioWaveform;

    pub fn range_peak(waveform: &AudioWaveform, start: u64, end: u64) -> (f32, f32) {
        waveform.range_peak_frames(start, end)
    }

    pub fn peak_level_blocks(waveform: &AudioWaveform) -> Vec<u64> {
        waveform
            .peak_levels
            .iter()
            .map(|level| level.bucket)
            .collect()
    }

    pub fn sample(waveform: &AudioWaveform, frame: u64) -> f32 {
        waveform.sample(frame)
    }
}
