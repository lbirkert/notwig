// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Original to notwig-rack and offered under MIT OR Apache-2.0. The callback
// and event-list handling were informed by 115dkk/vst-audio (MIT OR
// Apache-2.0, Copyright (c) 2026 115dkk) and DISTRHO/DPF (ISC, Copyright (C)
// 2012-2024 Filipe Coelho). This is a fundamentally different implementation;
// the original authors' attribution is preserved in the repository NOTICE.

//! Host-side state, dispatcher, and event transfer for VST 2 plugins.
//!
//! A VST 2 plugin never owns the host state directly: the host installs a
//! pointer in `AEffect::resvd1` and services every plugin-to-host request
//! through one C callback. This module owns that callback plus the shared
//! queues used to move parameter changes, gestures, and incoming MIDI/SysEx
//! events between the plugin and the core event model.

use crate::abi::{self, AEffect, EventList as VstEventList, MAX_EVENTS, MidiEvent, SysExEvent};
use crate::midi::midi_body;
use crate::time::{TimeState, load_f64};
use crate::{DEFAULT_BLOCK_SIZE, DEFAULT_SAMPLE_RATE};
use crossbeam_queue::ArrayQueue;
use notwig_rack_core::events::{Event, EventBody, MidiData};
use std::cell::Cell;
use std::ffi::{CString, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

thread_local! {
    pub(crate) static CURRENT_ID: Cell<i32> = const { Cell::new(0) };
    pub(crate) static PROCESS_LEVEL: Cell<isize> = const { Cell::new(1) };
}

pub(crate) struct HostShared {
    pub(crate) sample_rate: AtomicU64,
    pub(crate) block_size: AtomicUsize,
    pub(crate) output_events: ArrayQueue<Event>,
    dropped_events: AtomicU32,
    pub(crate) editor_open: AtomicBool,
    pub(crate) editor_size: AtomicU64,
    io_changed: AtomicBool,
    pub(crate) time: TimeState,
    directory: Option<CString>,
}

impl HostShared {
    pub(crate) fn new(directory: Option<CString>) -> Self {
        Self {
            sample_rate: AtomicU64::new(DEFAULT_SAMPLE_RATE.to_bits()),
            block_size: AtomicUsize::new(DEFAULT_BLOCK_SIZE),
            output_events: ArrayQueue::new(MAX_EVENTS),
            dropped_events: AtomicU32::new(0),
            editor_open: AtomicBool::new(false),
            editor_size: AtomicU64::new(0),
            io_changed: AtomicBool::new(false),
            time: TimeState::default(),
            directory,
        }
    }

    pub(crate) fn take_editor_size(&self) -> Option<(u32, u32)> {
        let packed = self.editor_size.swap(0, Ordering::AcqRel);
        if packed == 0 {
            None
        } else {
            Some(((packed >> 32) as u32, packed as u32))
        }
    }
}

/// Tracks the re-entrancy depth reported through `getCurrentProcessLevel`.
pub(crate) struct ProcessLevel(isize);

impl ProcessLevel {
    pub(crate) fn enter() -> Self {
        Self(PROCESS_LEVEL.replace(2))
    }
}

impl Drop for ProcessLevel {
    fn drop(&mut self) {
        PROCESS_LEVEL.set(self.0);
    }
}

/// Writes a NUL-terminated host string into a plugin-provided buffer.
fn write_host_string(destination: *mut c_void, text: &[u8]) -> isize {
    if destination.is_null() {
        return 0;
    }
    let length = text.len().min(63);
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr(), destination.cast::<u8>(), length);
        destination.cast::<u8>().add(length).write(0);
    }
    1
}

/// Reports which optional host features this implementation supports.
fn supports_feature(query: *mut c_void) -> isize {
    if query.is_null() {
        return 0;
    }
    let mut name = [0u8; 128];
    for (index, byte) in name.iter_mut().enumerate() {
        *byte = unsafe { query.cast::<u8>().add(index).read() };
        if *byte == 0 {
            return isize::from(matches!(
                &name[..index],
                b"sendVstEvents"
                    | b"sendVstMidiEvent"
                    | b"receiveVstEvents"
                    | b"receiveVstMidiEvent"
                    | b"sendVstTimeInfo"
                    | b"sizeWindow"
                    | b"startStopProcess"
                    | b"shellCategory"
            ));
        }
    }
    0
}

pub(crate) unsafe extern "C" fn host_callback(
    effect: *mut AEffect,
    opcode: i32,
    index: i32,
    value: isize,
    pointer: *mut c_void,
    option: f32,
) -> isize {
    if let Some(result) = dispatch_without_state(opcode, pointer) {
        return result;
    }

    if effect.is_null() {
        return match opcode {
            abi::HOST_GET_SAMPLE_RATE => DEFAULT_SAMPLE_RATE as isize,
            abi::HOST_GET_BLOCK_SIZE => DEFAULT_BLOCK_SIZE as isize,
            _ => 0,
        };
    }

    let state = unsafe { (*effect).resvd1.cast::<HostShared>() };
    if state.is_null() {
        return 0;
    }
    let state = unsafe { &*state };

    match opcode {
        abi::HOST_AUTOMATE => {
            if index >= 0 && option.is_finite() {
                enqueue(
                    state,
                    Event {
                        sample_offset: 0,
                        body: EventBody::ParamValue {
                            param_id: index as u32,
                            value: f64::from(option),
                        },
                    },
                );
            }
            1
        }
        abi::HOST_GET_TIME => state.time.pointer(load_f64(&state.sample_rate)),
        abi::HOST_PROCESS_EVENTS => unsafe { read_plugin_events(state, pointer) },
        abi::HOST_IO_CHANGED => {
            state.io_changed.store(true, Ordering::Release);
            1
        }
        abi::HOST_SIZE_WINDOW => {
            let fits = (1..=8192).contains(&index) && (1..=8192).contains(&value);
            if state.editor_open.load(Ordering::Acquire) && fits {
                state
                    .editor_size
                    .store(((index as u64) << 32) | value as u64, Ordering::Release);
                1
            } else {
                0
            }
        }
        abi::HOST_GET_SAMPLE_RATE => load_f64(&state.sample_rate) as isize,
        abi::HOST_GET_BLOCK_SIZE => state.block_size.load(Ordering::Relaxed) as isize,
        abi::HOST_GET_AUTOMATION_STATE => 1,
        abi::HOST_GET_DIRECTORY => state
            .directory
            .as_ref()
            .map_or(0, |directory| directory.as_ptr() as isize),
        abi::HOST_BEGIN_EDIT => {
            enqueue_gesture(state, index, true);
            1
        }
        abi::HOST_END_EDIT => {
            enqueue_gesture(state, index, false);
            1
        }
        _ => 0,
    }
}

/// Handles opcodes that only need process-wide state, never the instance.
fn dispatch_without_state(opcode: i32, pointer: *mut c_void) -> Option<isize> {
    let result = match opcode {
        abi::HOST_CURRENT_ID => CURRENT_ID.with(Cell::get) as isize,
        abi::HOST_VERSION => 2400,
        abi::HOST_GET_CURRENT_PROCESS_LEVEL => PROCESS_LEVEL.with(Cell::get),
        abi::HOST_CAN_DO => supports_feature(pointer),
        abi::HOST_GET_VENDOR_STRING | abi::HOST_GET_PRODUCT_STRING => {
            write_host_string(pointer, b"notwig-rack")
        }
        abi::HOST_GET_VENDOR_VERSION => 11_005,
        abi::HOST_GET_LANGUAGE => 1,
        _ => return None,
    };
    Some(result)
}

fn enqueue(state: &HostShared, event: Event) {
    if state.output_events.push(event).is_err() {
        state.dropped_events.fetch_add(1, Ordering::Relaxed);
    }
}

fn enqueue_gesture(state: &HostShared, index: i32, active: bool) {
    if index < 0 {
        return;
    }
    enqueue(
        state,
        Event {
            sample_offset: 0,
            body: EventBody::ParamGesture {
                param_id: index as u32,
                active,
            },
        },
    );
}

/// Drains the event pointers a plugin queued and converts them to core events.
#[allow(clippy::cast_ptr_alignment)]
unsafe fn read_plugin_events(state: &HostShared, pointer: *mut c_void) -> isize {
    if pointer.is_null() {
        return 0;
    }
    let base = pointer.cast::<u8>();
    let count = unsafe { base.cast::<i32>().read_unaligned() };
    if !(0..=MAX_EVENTS as i32).contains(&count) {
        state.dropped_events.fetch_add(1, Ordering::Relaxed);
        return 0;
    }

    let pointers = unsafe {
        base.add(std::mem::offset_of!(VstEventList, events))
            .cast::<*const c_void>()
    };
    for index in 0..count as usize {
        let event = unsafe { pointers.add(index).read_unaligned() };
        if event.is_null() {
            continue;
        }
        let kind = unsafe { event.cast::<i32>().read() };
        let byte_size = unsafe { event.cast::<i32>().add(1).read() };
        let readable = usize::try_from(byte_size).unwrap_or(0).saturating_add(8);
        match kind {
            abi::VST_MIDI_TYPE => unsafe {
                read_midi_event(state, event.cast::<MidiEvent>(), readable);
            },
            abi::VST_SYSEX_TYPE => unsafe {
                read_sysex_event(state, event.cast::<SysExEvent>(), readable);
            },
            _ => {
                state.dropped_events.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    1
}

unsafe fn read_midi_event(state: &HostShared, event: *const MidiEvent, readable: usize) {
    if readable < std::mem::size_of::<MidiEvent>() {
        state.dropped_events.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let midi = unsafe { event.read() };
    let offset = u32::try_from(midi.delta_frames.max(0)).unwrap_or(0);
    enqueue(
        state,
        Event {
            sample_offset: offset,
            body: EventBody::Midi(midi_body(midi.midi_data)),
        },
    );
}

unsafe fn read_sysex_event(state: &HostShared, event: *const SysExEvent, readable: usize) {
    let needed = std::mem::offset_of!(SysExEvent, sysex_dump) + std::mem::size_of::<*mut u8>();
    if readable < needed {
        state.dropped_events.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let sysex = unsafe { event.read() };
    let length = usize::try_from(sysex.dump_bytes.max(0)).unwrap_or(0).min(8);
    if length == 0 || sysex.sysex_dump.is_null() {
        return;
    }
    let mut data = [0u8; 8];
    unsafe {
        ptr::copy_nonoverlapping(sysex.sysex_dump, data.as_mut_ptr(), length);
    }
    let offset = u32::try_from(sysex.delta_frames.max(0)).unwrap_or(0);
    enqueue(
        state,
        Event {
            sample_offset: offset,
            body: EventBody::Midi(MidiData::Raw {
                len: length as u8,
                data,
            }),
        },
    );
}
