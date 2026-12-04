# Effekt architecture

`effekt` is a standalone Cargo workspace in the Notwig repository. It has its
own crate family, README, architecture guide, examples, and license files, and
is not coupled to Notwig crates.

## Layers

```mermaid
flowchart TD
    application --> umbrella["effekt umbrella (feature selection)"]
    umbrella --> editor["effekt-editor (optional native window host)"]
    umbrella --> format["format crate (clap / vst3 / vst2 / lv2 / au / au3)"]
    umbrella --> core["effekt-core (traits and shared value types)"]
```

`effekt-core` has no format FFI and no platform windowing. Every format
crate depends on it, never on the umbrella. The umbrella depends only on selected
format crates so a host can avoid unused format dependencies.

## Core contracts

- `PluginScanner` discovers format descriptors.
- `PluginCore` owns format metadata, parameters, state, latency, and editor
  access.
- `Plugin<S>` adds activation and processing.
- `PluginEditor` attaches one native editor view to a `WindowHandle`.
- `ProcessContext` carries buffers, events, transport, and timing data.

Format wrappers convert native types at their boundary. Application policy,
threading, device graphs, and project state stay outside this library.

## Editor host

`effekt-editor::EditorWindow` owns the outer native window and the editor
plugin instance. It is deliberately format-agnostic:

- macOS: `NSWindow`/`NSView`.
- Linux: `winit` X11 window; plugins receive an X11 window id.
- Windows: `winit` Win32 window; plugins receive an `HWND`.

The same public methods work on every platform: open, focus, pump, resize,
parameter get/set polling, state save/load, monitor audio processing, and PNG
capture. `WindowHost` owns the process-wide platform event loop and selected
Linux backend. Callers create it on the main thread, pass it to
`EditorWindow::open`, and call `WindowHost::pump` each UI frame.

Linux selects X11 or Wayland at runtime. Set
`EFFEKT_PLUGIN_EDITOR_BACKEND=x11|wayland` to override `Auto`, or pass
`WindowHostOptions { backend: WindowBackendPreference::... }`.

Notwig-specific descriptor, engine, and monitor plumbing lives in Notwig, not in
this library.

## Threading and real-time rules

- Scanner and load APIs may block; callers keep them off the audio thread.
- Native editor windows run on the process main/UI thread.
- `Plugin::process` is real-time-sensitive; format wrappers do not allocate or
  block on the processing path.
- Editor monitor processing is separate from the DSP instance and may run from
  the UI loop.
- State crosses the editor/DSP boundary only through explicit blobs and
  parameters.

## Versioning

The crates share the `0.1.0` version. Format crates can be depended on
individually, so additive public API changes are preferred; breaking changes
need a coordinated version bump across the crate family.

## Adding a format

1. Add an `effekt-<format>` crate depending only on `effekt-core`.
2. Implement `PluginScanner`, `PluginCore`, `Plugin<S>`, and `PluginEditor`.
3. Keep the native ABI, SDK, and platform types inside that crate.
4. Add a feature to the umbrella crate and document platform requirements.
5. Add scanner/load/process/state/editor tests.
