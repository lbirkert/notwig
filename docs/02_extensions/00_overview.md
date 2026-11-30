# Extension Overview

Notwig extensions add devices, commands, audio-editor sub-editors, and bottom
panels, and can register typed interface instances on extension points. An
extension can be built as a portable WebAssembly module or as a native shared
library for the current platform. Both targets share the same author-facing
API. An extension can provide:

- device metadata and parameters through a `DeviceSpec`;
- real-time DSP through the `DeviceExtension` trait;
- a custom panel drawn with the guest egui API and shared `notwig-ui`
  components;
- commands with runtime metadata, a bounded `CommandContext`, validated edit
  families, command palette entries, and default keybindings;
- bottom panels drawn with the guest egui API and opened by command;
- typed interfaces and UI implementations registered on extension points;
- asynchronous typed-interface methods that can suspend while calling another
  extension (typed commands, descriptors, and UI draws run through the host
  scheduler).

Typed interfaces receive an owned `&Cx` for `get_extension` and
`get_extensions`; the host owns the task stack and drives the call chain to
completion. Real-time DSP is a separate synchronous `DeviceExtension` contract,
not a typed interface.

### Two execution models

```mermaid
flowchart LR
  Device["DeviceExtension<br/>sync Rust calls"] -->|audio/UI ABI| DSP["audio callback<br/>and device panel"]
  Typed["Typed extension trait<br/>async methods"] -->|task ABI| Scheduler["host scheduler<br/>Frame stack"]
  Scheduler --> Calls["host call table<br/>targets + replies"]
  Calls --> Other["other extension"]
```

| Surface | Author style | Runtime |
| --- | --- | --- |
| `DeviceExtension` DSP and panel | synchronous | dedicated block/UI ABI; never enters the task scheduler |
| `CommandExtension` and custom data traits | `async fn` | host task scheduler; may await another extension |
| `AudioSubEditorExtension` and `BottomPanelExtension` | synchronous UI body | the macro runs the frame as a ready task each UI frame |

Typed UI implementations are written like ordinary egui code. The generated
adapter owns the guest egui context and completes the async trait method in the
same frame. Data methods genuinely suspend across extension calls.

Extensions never receive the host `egui::Context`, host pointers to application
state, or the project document. The extension runs a private egui context and
returns validated tessellated meshes, texture deltas, and parameter actions.

## Architecture

```mermaid
flowchart LR
  subgraph Extension["extension (WASM or native)"]
    Spec["DeviceExtension::spec"]
    Proc["DeviceExtension::process"]
    Draw["DeviceExtension::draw"]
    Cmd["CommandExtension"]
    Audio["AudioSubEditorExtension"]
    Panel["BottomPanelExtension"]
  end

  subgraph Host["notwig-ext host"]
    Validate["DeviceSpec validation"]
    Buffers["audio buffers"]
    Frame["PanelFrame + actions"]
    Ctx["bounded context / effect"]
    Clip["bounded clip context"]
    PanelCtx["bounded panel context"]
  end

  subgraph UI["notwig-ui"]
    Chain["device chain"]
    Engine["engine"]
    Panels["panels"]
    Palette["command palette"]
    AudioEditor["audio editor"]
    BottomPanel["bottom panel"]
  end

  Spec --> Validate --> Chain
  Proc --> Buffers --> Engine
  Draw --> Frame --> Panels
  Cmd --> Ctx --> Palette
  Audio --> Clip --> AudioEditor
  Panel --> PanelCtx --> BottomPanel
```

- `notwig-ext-api` is the author-facing SDK. It has no `wasmtime`, `libloading`,
  or I/O. It exposes the guest egui runner and wire types.
- `notwig-ext` is the host. It discovers packages, selects the first supported
  entrypoint, runs WASM with `wasmtime` on native or the browser `WebAssembly`
  API in the browser build, and loads native shared libraries with `libloading`
  on desktop. It enforces WASM resource limits and creates device instances.
  The browser build loads WASM entrypoints only, discovers them from extracted
  packages in OPFS, and installs packages from the same JSON index as the native
  app.
- `notwig-ui` composites the returned panel frame and applies validated
  parameter actions. Extension panels use its shared knobs, meters, labels,
  sections, toggles, and dropdowns. Extension and built-in bottom panels are
  registered through the same `EP_NOTWIG_BOTTOM_PANEL` point; built-ins use the
  fixed, non-uninstallable `notwig.core` / `Notwig Core` owner.
- Extension-point constants use the `EP_` prefix (`EP` = extension point), such
  as `EP_NOTWIG_DEVICES`, `EP_COMMANDS`,
  `EP_NOTWIG_AUDIO_EDITOR_SUB_EDITOR`, `EP_NOTWIG_BOTTOM_PANEL`, and
  `EP_NOTWIG_CLIPBOARD`. Extension traits are registered on points; interfaces
  add a generated `Handle`, structural `HASH` + `ABI_VERSION`, and typed
  request/response payloads.
  Extension-trait methods are async. Native and browser hosts run typed
  descriptors, commands, and UI draws through the task scheduler; guest task
  exports and package-to-package scheduling are implemented. The legacy
  `notwig_ext_invoke` export remains for older packages. The development design
  is in [`Extension System`](../03_development/19_extension_system.md); the frame
  stack and ABI are in
  [`Task Runtime`](../03_development/30_task_runtime.md).
- `cargo notwig-ext` scaffolds extensions and builds target-specific ZIPs. It
  reads a source `extension.json` without `entrypoints`, adds the selected
  entrypoint, filters `includes` by target, removes `includes`, and bundles the
  artifact, manifest, icon, and extra files.

The extension ABI is versioned separately from the package manifest. The current
ABI version is `10`. The manifest layout is versioned separately: device-only
packages may omit `manifest_version`, while command and audio sub-editor
contributions require version `2`. The WASM and native ABIs are different
transport layers around the same Rust API.

## What an extension can do

An extension can:

- add one or more audio effects or instruments to the device browser;
- add commands that read the current selection and return validated edits, such
  as humanizing MIDI notes;
- add audio-editor sub-editors that draw their own panel and commit host-owned
  edits, such as clip pan;
- read and write interleaved `f32` audio;
- declare continuous, boolean, enum, and discrete parameters;
- report processing latency;
- declare a serial container device with a host-owned child chain, including a
  wet FX chain;
- draw a custom panel with the real egui API inside its own context;
- use shared `notwig-ui` controls and the shared color palette;
- request a repaint or a cursor change.

A sandboxed WASM extension cannot:

- access the filesystem, network, threads, or wall clock;
- read or mutate the project document;
- load native plugins;
- create host tabs, windows, or arbitrary host UI;
- mutate the project document directly from a command;
- store a playback-affecting curve outside host-modeled clip data.

The native wasmtime host enforces a 64 MiB memory limit and fuel per call. The
browser host runs inside the browser sandbox but does not add an explicit
memory or fuel cap, so those limits are not available there.

A native extension is not sandboxed and runs with the application's privileges.
Install native extensions only from trusted sources.

## Where to go next

1. [Quickstart](01_quickstart.md) builds and installs a working device.
2. [Package and Manifest](02_package_and_manifest.md) defines the installable
   layout and target selection.
3. [Device and Panel API](03_device_api.md) covers `DeviceExtension`,
   parameters, ports, DSP, latency, and device panels.
4. [Command API](06_command_api.md) covers the typed `CommandExtension`
   interface, the bounded context, host edit families, the palette, and
   keybindings.
5. [Editor Surfaces](07_audio_sub_editor_api.md) covers extension-rendered
   audio sub-editors and editor bottom panels, including the shared curve editor
   and waveform underlay.
6. [Testing and Distribution](05_testing_and_distribution.md) covers tests,
   the bundled devices, packaging, and index publishing.
