// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Original to notwig-rack and offered under MIT OR Apache-2.0. The time
// record layout was informed by DISTRHO/DPF distrho/src/DistrhoPluginVST2.cpp
// (ISC, Copyright (C) 2012-2024 Filipe Coelho) and 115dkk/vst-audio (MIT OR
// Apache-2.0, Copyright (c) 2026 115dkk). This is a fundamentally different
// implementation; the original authors' attribution is preserved in the
// repository NOTICE.

//! Lock-free transport data handed to plugins through `audioMasterGetTime`.
//!
//! The plugin may ask for time information at any point, often from the audio
//! thread, so the host keeps the latest values in atomics and builds the
//! [`TimeInfo`] snapshot on demand. The returned pointer is owned by the
//! calling thread and stays valid until that thread asks again.

use crate::abi::{self, TimeInfo};
use notwig_rack_core::transport::TransportInfo;
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

thread_local! {
    static SNAPSHOT: UnsafeCell<TimeInfo> = const { UnsafeCell::new(TimeInfo::ZERO) };
}

pub(crate) struct TimeState {
    sample_position: AtomicU64,
    ppq_position: AtomicU64,
    tempo: AtomicU64,
    bar_start: AtomicU64,
    cycle_start: AtomicU64,
    cycle_end: AtomicU64,
    numerator: AtomicU32,
    denominator: AtomicU32,
    flags: AtomicU32,
}

impl Default for TimeState {
    fn default() -> Self {
        Self {
            sample_position: AtomicU64::new(0),
            ppq_position: AtomicU64::new(0),
            tempo: AtomicU64::new(0),
            bar_start: AtomicU64::new(0),
            cycle_start: AtomicU64::new(0),
            cycle_end: AtomicU64::new(0),
            numerator: AtomicU32::new(0),
            denominator: AtomicU32::new(0),
            flags: AtomicU32::new(0),
        }
    }
}

impl TimeState {
    pub(crate) fn update(&self, transport: Option<TransportInfo>) {
        let transport = transport.unwrap_or_default();
        let mut flags = 0i32;

        store_f64(
            &self.sample_position,
            transport.song_position_samples.unwrap_or(0) as f64,
        );

        store_f64(&self.tempo, transport.tempo_bpm.unwrap_or(0.0));
        if transport.tempo_bpm.is_some() {
            flags |= abi::KVST_TEMPO_VALID;
        }

        store_f64(
            &self.ppq_position,
            transport.song_position_beats.unwrap_or(0.0),
        );
        if transport.song_position_beats.is_some() {
            flags |= abi::KVST_PPQ_POS_VALID;
        }

        store_f64(&self.bar_start, transport.bar_start_beats.unwrap_or(0.0));
        if transport.bar_start_beats.is_some() {
            flags |= abi::KVST_BARS_VALID;
        }

        if let Some((numerator, denominator)) = transport.time_signature {
            self.numerator.store(numerator, Ordering::Relaxed);
            self.denominator.store(denominator, Ordering::Relaxed);
            flags |= abi::KVST_TIME_SIG_VALID;
        } else {
            self.numerator.store(0, Ordering::Relaxed);
            self.denominator.store(0, Ordering::Relaxed);
        }

        store_f64(&self.cycle_start, 0.0);
        store_f64(&self.cycle_end, 0.0);

        if transport.playing {
            flags |= abi::KVST_TRANSPORT_PLAYING;
        }
        if transport.recording {
            flags |= abi::KVST_TRANSPORT_RECORDING;
        }
        if transport.loop_active {
            flags |= abi::KVST_TRANSPORT_CYCLE_ACTIVE;
        }

        #[allow(clippy::cast_possible_truncation)]
        self.flags.store(flags as u32, Ordering::Relaxed);
    }

    pub(crate) fn pointer(&self, sample_rate: f64) -> isize {
        let snapshot = TimeInfo {
            sample_position: load_f64(&self.sample_position),
            sample_rate,
            nano_seconds: 0.0,
            ppq_position: load_f64(&self.ppq_position),
            tempo: load_f64(&self.tempo),
            bar_start_position: load_f64(&self.bar_start),
            cycle_start_position: load_f64(&self.cycle_start),
            cycle_end_position: load_f64(&self.cycle_end),
            time_sig_numerator: self.numerator.load(Ordering::Relaxed) as i32,
            time_sig_denominator: self.denominator.load(Ordering::Relaxed) as i32,
            smpte_offset: 0,
            smpte_frame_rate: 0,
            samples_to_next_clock: 0,
            flags: self.flags.load(Ordering::Relaxed) as i32,
        };
        SNAPSHOT.with(|cell| {
            unsafe { cell.get().write(snapshot) };
            cell.get() as isize
        })
    }
}

fn store_f64(target: &AtomicU64, value: f64) {
    target.store(value.to_bits(), Ordering::Relaxed);
}

pub(crate) fn load_f64(source: &AtomicU64) -> f64 {
    f64::from_bits(source.load(Ordering::Relaxed))
}
