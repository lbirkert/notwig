// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Original to notwig-rack and offered under MIT OR Apache-2.0. The MIDI-list
// layout was informed by DISTRHO/DPF distrho/src/DistrhoPluginVST2.cpp (ISC,
// Copyright (C) 2012-2024 Filipe Coelho) and 115dkk/vst-audio (MIT OR
// Apache-2.0, Copyright (c) 2026 115dkk). This is a fundamentally different
// implementation; the original authors' attribution is preserved in the
// repository NOTICE.

//! Conversion between core MIDI events and the VST 2 event buffer.
//!
//! VST 2 carries channel-voice messages in a fixed [`MidiEvent`] and longer
//! payloads (`SysEx`) in a separate [`SysExEvent`] that points at external
//! bytes. The functions here translate a [`MidiData`] value into raw status
//! bytes, decode incoming bytes, and append both event kinds to an
//! [`EventList`].

use crate::abi::{self, EventList as VstEventList, MAX_EVENTS, MidiEvent, SysExEvent};
use notwig_rack_core::events::MidiData;

/// Up to eight raw MIDI bytes plus the number that are meaningful.
pub(crate) struct RawMidi {
    pub(crate) len: u8,
    pub(crate) data: [u8; 8],
}

/// Builds the status/data bytes for a core MIDI value.
///
/// Returns `None` for an empty raw message, which has nothing to send.
pub(crate) fn midi_to_bytes(midi: MidiData) -> Option<RawMidi> {
    let mut data = [0u8; 8];
    let len: u8 = match midi {
        MidiData::NoteOn {
            channel,
            note,
            velocity,
        } => {
            data[..3].copy_from_slice(&[0x90 | channel & 0x0F, note, velocity]);
            3
        }
        MidiData::NoteOff {
            channel,
            note,
            velocity,
        } => {
            data[..3].copy_from_slice(&[0x80 | channel & 0x0F, note, velocity]);
            3
        }
        MidiData::PolyAftertouch {
            channel,
            note,
            pressure,
        } => {
            data[..3].copy_from_slice(&[0xA0 | channel & 0x0F, note, pressure]);
            3
        }
        MidiData::ControlChange {
            channel,
            controller,
            value,
        } => {
            data[..3].copy_from_slice(&[0xB0 | channel & 0x0F, controller, value]);
            3
        }
        MidiData::ProgramChange { channel, program } => {
            data[..2].copy_from_slice(&[0xC0 | channel & 0x0F, program]);
            2
        }
        MidiData::ChannelAftertouch { channel, pressure } => {
            data[..2].copy_from_slice(&[0xD0 | channel & 0x0F, pressure]);
            2
        }
        MidiData::PitchBend { channel, value } => {
            let lsb = (value & 0x7F) as u8;
            let msb = ((value >> 7) & 0x7F) as u8;
            data[..3].copy_from_slice(&[0xE0 | channel & 0x0F, lsb, msb]);
            3
        }
        MidiData::Raw { len, data: raw } => {
            let len = len.min(8);
            data[..usize::from(len)].copy_from_slice(&raw[..usize::from(len)]);
            len
        }
    };
    (len != 0).then_some(RawMidi { len, data })
}

/// Decodes the four status/data bytes carried by a VST 2 [`MidiEvent`].
pub(crate) fn midi_body(bytes: [u8; 4]) -> MidiData {
    let channel = bytes[0] & 0x0F;
    match bytes[0] & 0xF0 {
        0x80 => MidiData::NoteOff {
            channel,
            note: bytes[1],
            velocity: bytes[2],
        },
        0x90 if bytes[2] == 0 => MidiData::NoteOff {
            channel,
            note: bytes[1],
            velocity: 0,
        },
        0x90 => MidiData::NoteOn {
            channel,
            note: bytes[1],
            velocity: bytes[2],
        },
        0xA0 => MidiData::PolyAftertouch {
            channel,
            note: bytes[1],
            pressure: bytes[2],
        },
        0xB0 => MidiData::ControlChange {
            channel,
            controller: bytes[1],
            value: bytes[2],
        },
        0xC0 => MidiData::ProgramChange {
            channel,
            program: bytes[1],
        },
        0xD0 => MidiData::ChannelAftertouch {
            channel,
            pressure: bytes[1],
        },
        0xE0 => MidiData::PitchBend {
            channel,
            value: u16::from(bytes[1]) | (u16::from(bytes[2]) << 7),
        },
        _ => MidiData::Raw {
            len: 3,
            data: [bytes[0], bytes[1], bytes[2], 0, 0, 0, 0, 0],
        },
    }
}

/// Appends a channel-voice event to the list at `offset` frames.
pub(crate) fn push_midi_event(
    list: &mut VstEventList,
    events: &mut [MidiEvent; MAX_EVENTS],
    offset: u32,
    bytes: &[u8; 8],
) {
    let index = list.num_events as usize;
    if index >= MAX_EVENTS {
        return;
    }
    events[index] = MidiEvent {
        kind: abi::VST_MIDI_TYPE,
        byte_size: (std::mem::size_of::<MidiEvent>() - 8) as i32,
        delta_frames: i32::try_from(offset).unwrap_or(i32::MAX),
        midi_data: [bytes[0], bytes[1], bytes[2], bytes[3]],
        ..MidiEvent::default()
    };
    list.events[index] = (&raw const events[index]).cast();
    list.num_events += 1;
}

/// Appends a `SysEx` event, copying up to eight bytes from `data`.
pub(crate) fn push_sysex_event(
    list: &mut VstEventList,
    events: &mut [SysExEvent; MAX_EVENTS],
    bytes: &mut [[u8; 8]; MAX_EVENTS],
    offset: u32,
    data: &[u8],
) {
    let index = list.num_events as usize;
    if index >= MAX_EVENTS {
        return;
    }
    let length = data.len().min(8);
    bytes[index][..length].copy_from_slice(&data[..length]);
    events[index] = SysExEvent {
        kind: abi::VST_SYSEX_TYPE,
        byte_size: (std::mem::size_of::<SysExEvent>() - 8) as i32,
        delta_frames: i32::try_from(offset).unwrap_or(i32::MAX),
        dump_bytes: length as i32,
        sysex_dump: bytes[index].as_mut_ptr(),
        ..SysExEvent::default()
    };
    list.events[index] = (&raw const events[index]).cast();
    list.num_events += 1;
}
