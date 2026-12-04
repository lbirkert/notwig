# notwig-engine

Real-time playback and offline rendering.

## Purpose

`notwig-engine` executes a compiled plan. It owns the authoritative runtime
playhead, transport state, track/device runtime instances, metering, and RT
events. The document is never mutated here.

## Owns

- `Engine`: plan/schedule application, transport, block processing, and offline
  rendering.
- `EngineControl`/`ControlHandle`: the app/audio control exchange.
- `EngineData`: app-owned control snapshot, optional transport update, and an
  optional prepared runtime.
- `PreparedRuntime`: a fully built `ActivePlan` ready for the audio thread.
- `RuntimeLoader`: the plugin/runtime loader thread.
- `EngineConfig`: sample rate, channel count, and maximum block size.
- `ActivePlan` and track/device runtime state.
- Block chunking when a host block exceeds `max_block_size`.
- All-notes-off and tail rendering on stop.
- Meter and status events delivered through `RtEvent`.
- Latency compensation for track routing, sends, nested chains, and bypassed
  devices, using preallocated delay lines.
- Device factories for stock and hosted plugins.

## Does not own

- `ProjectDoc` mutation or project persistence.
- The OS audio stream (see `notwig-app/src/audio/`).
- Device specifications or graph compilation (see `notwig-core::dsp`).
- Plugin discovery, hosting, state, cache, and native editor adapters live in `plugins/`.
- UI state or meters rendering.

## Real-time rules

The audio callback path should not allocate, block, perform file/plugin I/O, or
run unbounded work. The app publishes control data into an exchange slot. The
audio thread tries the slot once per fixed frame interval, swaps boxes, and
applies the control data; retired values return to the app thread for disposal.
Heavy plan builds, plugin instantiation, and buffer allocation happen on the
engine build/plugin-loader thread, never on the audio thread. See
[`docs/03_development/02_audio_processing.md`](../../docs/03_development/02_audio_processing.md).

## Module map

| Module | Contents |
|---|---|
| `engine.rs` | `Engine`, transport, control sync, block processing |
| `engine/metronome.rs` | Metronome state and click rendering |
| `engine/offline.rs` | Offline render entry points |
| `control.rs` | `EngineData`, `EngineControl`, `ControlHandle`, `PreparedRuntime`, `RuntimeLoader` |
| `input.rs` | Shared input ring for monitoring and recording |
| `runtime.rs` | `ActivePlan` ownership, build orchestration, `TrackRuntime` |
| `runtime/bypass.rs` | Runtime device bypass that preserves latency and plugin state |
| `runtime/clips.rs` | Audio clip and slice rendering |
| `runtime/events.rs` | MIDI event collection and note priming |
| `runtime/graph.rs` | Processing order and processor construction |
| `runtime/low_latency.rs` | Low-latency monitor chains and device-block rendering |
| `runtime/routing.rs` | Gain/pan, main/send routing, metering |
| `factory.rs` | `DeviceFactory`, stock and plugin factories |

## Tests

`tests/render.rs` covers block chunking, transport, stop note-offs, and offline
rendering. `tests/control.rs` covers the shared control exchange, sync interval,
prepared-runtime installation, and playhead publication. `tests/pdc.rs` covers
flat and nested latency alignment and send phase coherence. `tests/input.rs`,
`tests/preview.rs`, `tests/status.rs`, and `tests/transport.rs` cover input
rings, preview notes, runtime faults, and loop/transport behavior. `notwig-app`
tests cover the async build/swap path end to end.
