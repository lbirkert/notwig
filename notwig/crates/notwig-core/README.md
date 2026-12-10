# notwig-core

The canonical domain model and protocol for Notwig.

## Purpose

`notwig-core` defines the project document and the pure operations that change
it. It is the lowest layer of the workspace and has no workspace dependencies.
Everything that needs to describe project state, time, tracks, clips, devices,
or commands uses the types in this crate.

## Owns

- `ProjectDoc` and its validation.
- Typed IDs (`Id<T>`, `TrackId`, `ClipId`, `DeviceId`, ...).
- Musical and audio time, ranges, units, colors, and `TempoMap`.
- Track kinds, mixer state, routing, and track forest projections.
- Arranger clips: MIDI notes and audio slices.
- Command/engine protocol types: `CommandPayload`, `EngineMsg`, `RtEvent`,
  `PlaybackSchedule`, and `PlanHandle`.
- `apply(doc, command)`, which returns the new document, a delta, and engine
  messages.
- The shared editing algebra in `edit/`.
- Snap levels and musical-time conversion (`snap`, `beats_to_time`).
- Encoded note events (`note`) and curve-edit operations (`curve_selection`).
- Device contracts, parameter definitions, plan compilation, stock devices,
  factories, and editor monitoring in `dsp/`.

## Does not own

- File or bundle I/O (see `notwig-project`).
- UI or `egui` state (see `notwig-ui`).
- Real-time audio execution (see `notwig-engine`).
- Plugin loading (see `notwig-engine::plugins`).
- Device UI layout (see `notwig-ui`).
- ID allocation or randomness. Callers supply stable IDs for created entities.

## Features

- `rand` (default): enables UUID v4 generation for command-application paths
  that still allocate IDs internally. Disable it for wasm extension builds that
  only need domain types; those paths fall back to a deterministic counter.

## Module map

| Module | Contents |
|---|---|
| `domain.rs` | `ProjectDoc`, metadata, assets, devices, chains, transport |
| `ids.rs` | Typed opaque entity IDs |
| `time.rs` | `TimeMus`, `TimeAudio`, `RangeMus`, `Rational`, `TempoMap`, units |
| `tracks.rs` | Track kinds, mixer, routing, `TrackForest` |
| `sequencer.rs` | `ClipEntity`, `MidiClipData`, `AudioClipData`, `AudioSlice`, audio gain curves |
| `curve.rs` | Ordered time/value curves, curvature interpolation, validation, and stable curve fingerprints |
| `selection.rs` | Canonical arranger/editor selection types and stale-reference pruning |
| `clipboard.rs` | Shared arranger, audio-clip, curve, and device clipboard payloads |
| `snap.rs` | Snap levels, adaptive steps, and musical-time snapping |
| `note.rs` | 12-byte note-event encoding shared with the extension ABI |
| `curve_selection.rs` | Shared copy/cut/paste/duplicate/delete curve operations |
| `protocol/` | Commands, deltas, queries, plans, schedules, engine messages, RT events |
| `apply/` | Command application by family: transport, tracks, clips, notes, devices, assets, audio; `apply` enforces an end-state document validation |
| `edit/` | Edit algebra (`algebra/`: materialize, delete, paste, move, trim) and arranger adapter |
| `dsp/devices.rs` | Device/processor traits, ports, process context |
| `dsp/params.rs` | Parameter specs, ranges, smoothing, normalized mapping |
| `dsp/registry.rs` | Type ID and highest-version resolution |
| `dsp/graph.rs` | `compile` and `CompiledPlan` |
| `dsp/stock/` | Stock specs, Tool, EQ, Chain, and shared biquad math |
| `dsp/factory.rs` | `DeviceFactory`, stock factory, and composite factory |
| `dsp/container.rs` | Host-owned container stage/child-chain routing and wet path |
| `dsp/monitor.rs` | Lock-free audio monitor ring for plugin editor instances |
| `dsp/smoothing.rs` | Smoothing primitives |

## Public surface

The crate re-exports its stable domain types from `lib.rs`. Internal helpers
stay private. New public items should be coherent, documented, and intended as
part of the crate contract.

## Tests

Integration tests live in `tests/`:

- `edit_algebra.rs` — algebra unit tests, laws, and property tests.
- `domain_flow.rs` — command application and document flows.
- `apply_validation.rs` — end-state validation at the `apply` boundary.
- `tempo_audio.rs` — sample-locked audio rescaling and lane overlap resolution.
- `midi_notes.rs` — MIDI note command validation and editing.
- `schedule_emission.rs` — playback schedule extraction from the document.
- `curve.rs` — ordering, validation, curvature interpolation, and curve fingerprints.
- `selection.rs` — canonical arranger/editor selection state and pruning.
- `recording.rs` — record-arm, input selection, monitoring, and recording state.
- `dsp_stock.rs` — stock device behavior, including allocation-free chain blocks.
- `dsp_graph.rs` — bypass, nested-chain, latency, and registry version selection.
- `dsp_container.rs` — host-owned container routing, wet path, nesting, and oversized blocks.
- `time.rs`, `ids.rs` — time and identity behavior.

## Benchmarks

`benches/dsp.rs` uses Criterion to measure Tool, EQ, Chain, plan compilation, EQ
magnitude response, and pan gains:

```sh
cargo bench -p notwig-core
```

See the archived [`docs/archive/03_development/03_editing.md`](../../docs/archive/03_development/03_editing.md) for the editing contract.
