# Plugins

`notwig-engine::plugins` is the only module that knows plugin formats. It owns the
format-agnostic host/adapter contracts, discovery and cache, metadata probing,
instances, state, and native editor windows. `notwig-engine` bridges instances
into the device graph. Native desktop builds compile VST3, VST2, CLAP, LV2, AU,
and AU3, though AU/AU3 register only on Apple; the browser has an empty catalog.

Related: [`Audio Processing`](02_audio_processing.md),
[`Engine Process and Supervision`](15_engine_process_and_supervision.md), and
[`Logging and Diagnostics`](22_logging_and_diagnostics.md).

## Vendored notwig-rack

`notwig-rack` is a self-contained plugin-wrapper family vendored under
`crates/notwig-rack`. It is not coupled to Notwig crates and has its own
architecture guide, examples, and license files. Notwig consumes it through
`notwig-engine::plugins`; the rack knows formats and native windows, while Notwig owns
device graphs, policy, project state, and transport.

```mermaid
flowchart TB
  App[notwig-engine::plugins adapters] --> Umbrella[notwig-rack umbrella]
  Umbrella --> Editor[notwig-rack-editor]
  Umbrella --> VST3[notwig-rack-vst3]
  Umbrella --> VST2[notwig-rack-vst2]
  Umbrella --> CLAP[notwig-rack-clap]
  Umbrella --> LV2[notwig-rack-lv2]
  Umbrella --> AU[notwig-rack-au]
  Umbrella --> AU3[notwig-rack-au3]
  Umbrella --> ARA[notwig-rack-ara]
  VST3 --> Core[notwig-rack-core]
  VST2 --> Core
  CLAP --> Core
  LV2 --> Core
  AU --> Core
  AU3 --> Core
  ARA --> Core
  Editor --> Core
```

| Rack crate | Responsibility |
| --- | --- |
| `notwig-rack-core` | Format-agnostic traits and values: `PluginScanner`, `PluginCore`, `Plugin<S>`, `PluginEditor`, `ProcessContext`, `WindowHandle` |
| `notwig-rack-<format>` | One native SDK/ABI per crate; discovers descriptors, loads instances, maps parameters/state/latency/editor |
| `notwig-rack-editor` | Outer native window, platform event pump, editor sizing, parameter polling, PNG capture |
| `notwig-rack-ara` | Format-agnostic ARA 2.3 host runtime and document graph |
| `notwig-rack` | Umbrella crate with feature-selected format crates |

The core crate has no format FFI and no platform windowing. Format crates depend
only on core, never on the umbrella. A host can depend on one format crate
without pulling in the others. `notwig-engine::plugins` is the only Notwig module that
turns these wrappers into `DeviceProcessor`s.

### Control flow

```mermaid
sequenceDiagram
  participant Catalog as UI PluginCatalog
  participant Adapter as Format adapter
  participant Rack as notwig-rack plugin
  participant Factory as PluginDeviceFactory
  participant Engine as Engine loader
  participant Audio as Audio callback

  Catalog->>Adapter: scan paths / registry
  Adapter->>Rack: PluginScanner::scan
  Rack-->>Adapter: descriptors
  Factory->>Adapter: load(descriptor)
  Adapter->>Rack: PluginCore/load
  Engine->>Rack: prepare(rate, block, layout)
  Engine->>Rack: set_param / state
  Audio->>Rack: process(interleaved stereo, events, transport)
  Rack-->>Audio: processed channels / status
```

The rack does not decide scan roots, blacklist policy, project state, or graph
topology. Those live in `notwig-engine::plugins` and `notwig-app`.
The rack's `Plugin::process` is real-time-sensitive; format crates keep native
ABI types and platform windows inside their own crate.

## 1. Contracts

| Contract | Implemented by | Responsibility |
| --- | --- | --- |
| `HostAdapter` | VST3/VST2/CLAP/LV2/AU/AU3 adapters, `UnavailableAdapter` | Declares a format; `scan` returns descriptors; `load` returns an instance; `open_editor` defaults to `BackendUnavailable`. |
| `PluginHost` | `PluginHost` | Holds adapters in registration order, the scan cache, an optional probe, and probed metadata. Resolves an adapter by format and gates loads on blacklist/feature state. |
| `PluginProbe` | App `SubprocessProbe` | Runs plugin metadata loading outside the host process; returns serializable `PluginMetadata`. |
| `PluginInstance` | `RackPluginInstance` | Extends `DeviceProcessor` with capabilities, state save/load, and parameter descriptions. |
| `DeviceProcessor` | `RackPluginInstance`, stock devices | `prepare`, `reset`, `set_param`, `process`, `latency`; the engine calls these from its build and audio paths. |
| `PluginDeviceFactory` | `notwig-engine` | Selects stock processors first, else loads a descriptor through `PluginHost`, restores state, and wraps the instance for graph construction. |

### How Notwig maps rack contracts

| Rack contract | Notwig bridge |
| --- | --- |
| `PluginScanner` | `HostAdapter::scan` per format adapter |
| `PluginCore` | Metadata, parameters, state, latency, editor capability |
| `Plugin<S>` | `RackPluginInstance` as a `DeviceProcessor` |
| `PluginEditor` | `notwig-rack-editor` window driven by `NativePluginWindow` |
| `ProcessContext` | Engine block, events, transport, and scratch buffers |

`notwig-engine` never names a format. It asks `PluginDeviceFactory` for a
`DeviceProcessor`; the factory selects stock or hosted processors and passes the
loaded rack instance into the graph as an ordinary device.

## 2. Discovery, cache, and probing

`PluginCache` is versioned JSON containing `ScanRecord { descriptor, blacklisted,
failures, last_error }` records. The schema version covers descriptor semantics;
loading a cache written by an older schema returns an empty cache, forcing one
fresh scan instead of reusing stale categories such as `is_instrument`. Three
recorded load/probe failures blacklist a type ID; scans skip blacklisted
entries. Cache persistence is best effort and is not part of project recovery.
`PluginHost::scan` walks each adapter with the supplied paths, records
descriptors, and sorts by format, path, then UID.

The app's `PluginCatalog` loads the cached list synchronously, then spawns a child
process running the same executable with `scan-plugins <cache-path>`. That child
constructs a `PluginHost`, scans the format adapters with empty paths so each
adapter uses its platform defaults, and writes the cache; the UI swaps in the
list when the child finishes. Scan roots are the normal macOS, Linux, and Windows
VST3/CLAP/VST2 locations plus the LV2 path and AU registry.

```mermaid
sequenceDiagram
  participant UI as UI PluginCatalog
  participant Scan as scan-plugins child
  participant Host as PluginHost
  participant Adapters as Format adapters
  participant Load as load-plugin child

  UI->>UI: load cache JSON
  UI->>Scan: spawn scan-plugins
  Scan->>Host: scan
  Host->>Adapters: scan paths / registry
  Adapters-->>Host: descriptors
  Host-->>Scan: descriptors
  Scan-->>UI: cache JSON written
  UI->>UI: poll descriptor list
  UI->>Load: probe_metadata (descriptor JSON on stdin)
  Load->>Host: load plugin
  Host-->>Load: metadata
  Load-->>UI: NOTWIG_PLUGIN_METADATA:{...}
```

The UI-side host installs `SubprocessProbe`, which caches by format, type ID,
path, modification time, and size. It starts `load-plugin` with a 30 s timeout and
parses the last `NOTWIG_PLUGIN_METADATA:` line. A child crash fails that plugin,
not the UI. `PluginHost::load` probes first when a probe is installed. The engine
process constructs `PluginHost::new()` without a probe, so its DSP loads are not
crash-isolated from the engine process.

The scan and probe children write diagnostics to `stderr`, never to the metadata
`stdout` channel. The UI captures that stream, forwards it through `tracing` at
`debug` into the app log, and logs the scan duration and descriptor count at
`info`. Per-plugin skip messages from the vendored rack scanners use `tracing`
instead of writing directly to the terminal. See
[`Logging and Diagnostics`](22_logging_and_diagnostics.md).

## 3. Scan and load threading

Discovery runs in a `scan-plugins` child; metadata probing runs in a `load-plugin`
child; plan compilation runs on the UI's `notwig-engine-build` thread; plugin
instantiation and preparation run on the engine child's `notwig-engine-loader`
thread. Only plugin `process` runs on the audio path. The engine factory owns a
`Mutex<PluginHost>` used solely while building processors.

## 4. Load, prepare, process, state, parameters, latency

`PluginDeviceFactory::create` first asks `StockDeviceFactory`, then looks up the
descriptor by type ID, calls `PluginHost::load`, restores the saved `PluginState`
if present, optionally attaches a monitor for an open editor, and returns a
`PluginDevice`. A missing descriptor or failed load returns `None`; graph building
then omits that processor without failing the build, so the chain passes audio
through silently.

`RackPluginInstance` maps the format-agnostic call to a `notwig_rack::Plugin<f32>`.
It uses a stereo contract: `prepare` deactivates, chooses a 2-in/2-out layout,
activates at the configured sample rate and block size, and sizes per-channel
scratch buffers. VST3 parameter updates are delivered to both the edit
controller and the audio processor: the wrapper queues `setParamNormalized`
changes and sends them as `I ParameterChanges` in the next process block, so
plugins with separate controller and processor classes receive host edits.
VST3 activation also queries the plugin's audio buses, configures the main
input/output bus as stereo, deactivates auxiliary buses, and supplies one
`AudioBusBuffers` entry per bus so plugins with sidechain or auxiliary buses
receive the bus count their process callback expects. `process` copies interleaved stereo into channel buffers, converts
note on/off events to channel-0 MIDI, supplies transport, calls the plugin, and
copies the output back. A plugin error or undersized scratch yields silence with
`overloaded: true`; `Sleep` yields `produced_silence: true`. MIDI output and
non-stereo buses are not surfaced.

State is a `PluginState { format, plugin_uid, plugin_version, blob }`.
`load_state` rejects a format/UID mismatch but treats version as informational.
The factory ignores restore errors. Parameter IDs are the plugin's `u32` ID widened
into a `ParamId` UUID; `set_param` only applies `f64` values and ignores plugin
errors. `describe_parameters` maps rack info into `ParamSpec`. Latency comes from
`DeviceProcessor::latency`: VST3 `getLatencySamples`, VST2 `initial_delay`, the
AU latency property, LV2's `lv2:reportsLatency` output control port, and CLAP's
`clap.latency` extension. Formats that expose native parameter values use a
logarithmic `NormMap` when the wrapper reports a logarithmic parameter (AU
`kAudioUnitParameterFlag_DisplayLogarithmic`, or Hz/seconds units with a
positive minimum), so host-normalized values match the plugin's own curve.
AU parameter get/set falls back from global scope to input and output scopes,
covering plugins whose parameters are not global. AU Boolean and Indexed units
are mapped to bool/enum parameters, and Hertz/seconds/rate units supply the
logarithmic normalization hint even when the plugin does not set the explicit
AU log flag. CLAP stepped parameters use the same step-count convention as VST3
(number of steps, not number of values).

VST3 scanning uses `IPluginFactory2::getClassInfo2` subcategories to classify
instruments. The VST3 `PClassInfo` category is always `Audio Module Class`, so
without this pass every VST3 audio module looks like an effect.

VST3 activation still requires a successful `setupProcessing` and
`setActive(true)`. A failed `IAudioProcessor::setProcessing(true)` is logged as
a warning and activation continues: some plugins return a failure result but
process correctly, and rejecting them makes otherwise usable plugins impossible
to host.

## 5. Editor hosting

Native editors live in the engine child, not the UI process. The adapter
`open_editor` hook is unused. The vendored `notwig-rack-editor` crate owns the
outer native window, platform event pump, editor sizing, parameter polling,
Space-key handling, and PNG capture. AppKit hosts macOS windows; Linux and
Windows use `winit` and pass an X11 window id, a Wayland surface, or `HWND` to
the plugin. `notwig_engine::plugins::NativePluginWindow`
is a thin adapter: it loads the plugin through the format adapter, maps
descriptor/state types, and feeds the engine monitor tap into the rack editor
instance. Each editor is a separate plugin instance from the DSP instance, so
state crosses the boundary only at open/close and through parameter messages.
Linux selects X11 or Wayland at runtime through `WindowHost`; set
`NOTWIG_PLUGIN_EDITOR_BACKEND=x11|wayland` to override `Auto`. Editor PNG
capture uses AppKit on macOS, X11 `GetImage` on Linux, and GDI on Windows;
Wayland capture is not implemented.

AU editor embedding resets the plugin view's origin to `(0, 0)` and prefers its
Auto Layout `fittingSize` or `intrinsicContentSize` when available, preventing
views that were laid out for their own window from appearing shifted or
absurdly wide in the host. Descendant overhang is only trusted when it is
modest; large overhangs are usually offscreen helper views and fall back to the
view frame. The
rack editor host also pins direct editor subviews back to the content origin
when the outer window snaps to the plugin's reported size; VST2/VST3 plugin
views otherwise keep stale autorezized origins after the initial resize. The
window explicitly enables its standard traffic-light buttons and activates the
accessory app after ordering a plugin window front, so close, minimize, and zoom
remain usable in the engine child process.

```mermaid
sequenceDiagram
  participant UI as UI process
  participant Host as engine-host EditorHost
  participant Window as NativePluginWindow

  UI->>Host: OpenEditor(descriptor, state, params)
  Host->>Window: open
  Window->>Window: load_state + set_parameter
  Host-->>UI: EditorOpened
  UI->>Host: SetParam / Focus / Close
  Host->>Window: set_parameter / focus / save_state
  Window-->>Host: poll_changes
  Host-->>UI: EditorParam (50 ms poll)
  Host-->>UI: EditorClosed { state }
  UI->>UI: store_plugin_state -> state/<device>.json
```

The UI applies an `EditorParam` as a document `SetParam`, publishes it to the DSP,
and mirrors UI-originated changes back with `SetEditorParam`. A monitor tap feeds
the editor instance so plugin meters and visualizers receive audio. Closing saves
state into the workspace and marks the project dirty; the app shutdown path waits
up to two seconds for these close events. Native windows are available on macOS,
Linux X11/Wayland, and Windows through `notwig-rack-editor`; unsupported targets
return `BackendUnavailable`. A crash loses live editor state that was not
previously closed.

## 6. Format adapters

| Format | Build gate | Discovery | Latency | State | Notes |
| --- | --- | --- | --- | --- | --- |
| VST3 | feature `vst3` | filesystem paths | `getLatencySamples` | yes | Editor supported. |
| VST2 | feature `vst2` | filesystem paths | `initial_delay` | chunk or parameter dump | Editor when flagged. |
| CLAP | feature `clap` | filesystem paths | `clap.latency` | `clap.state` | Editor via GUI extension. |
| LV2 | feature `lv2` | registry (paths ignored) | `reportsLatency` control port | lilv state string | Control ports exposed as parameters. |
| AU | feature `au` + Apple target | registry (paths ignored) | AU latency property | yes | macOS editor. |
| AU3 | feature `au3` + Apple target | registry (paths ignored) | delegates to AU v2 | yes | Load reuses the AU v2 loader. |
| ARA (CLAP/VST3/AU) | feature `ara` | per companion format | host runtime | per plugin | Framework-level only; Notwig does not yet map clips to ARA sources. |

`notwig-engine` exposes the plugin format features; the native app enables all six.
Adapter registration is feature-gated, and AU/AU3 are additionally gated to Apple
targets. Format enablement in `PluginFormat::enabled` is compiled-feature based.

## 7. ARA

`notwig-rack-ara` adds the format-agnostic ARA 2.3 host runtime, in-memory audio
and archive providers, and a checked document graph. CLAP, VST3, and AU expose
their companion discovery/binding entry points behind the `ara` feature; AU3
forwards to AU. `PluginInfo::supports_ara` carries scan-time capability.
`notwig-engine` forwards the feature and exposes `supports_ara` on descriptors
and capabilities; the app, engine, and UI do not yet map clips to ARA sources or
host ARA editors. The ARA host runtime lives in the vendored
`notwig-rack-ara` crate.

## 8. Real-time constraints and gaps

- CLAP and LV2 reuse event/pointer scratch buffers; VST3 still allocates its
  per-block event-list storage, and hosted plugins may allocate internally. The
  engine graph is allocation-free, but plugin processing is not guaranteed to be.
- Only stereo I/O is used. Sidechains, multi-bus layouts, MIDI channels other than
  0, and plugin-produced notes are not handled.
- Load failures in `PluginDeviceFactory::create` become an absent processor rather
  than an error. State-restore and parameter-set failures are also ignored.
  Low-latency monitor prepare failures are now reported as `RtEvent::Error`.
- Adapters zero output when a plugin reports a process error. The core status type
  cannot distinguish `Error` from overload, so the engine reports a device fault
  and sanitizes output without naming the plugin.
- `RackPluginInstance` reports `supports_state: true` and `reports_latency: true`
  for every format. CLAP latency now comes from the optional `clap.latency`
  extension; plugins that do not implement it still report `0`.
- The engine process uses no subprocess probe. A plugin that hard-crashes during
  DSP load or process takes down `engine-host`; the UI survives and can restart it.

## 9. Integration fixture and manual matrix

`crates/notwig-engine/tests/fixtures/truce_test_plugin` is a local truce
plugin with three parameters (gain, bypass, mode) and an editor. It is built
outside the Notwig workspace by `scripts/test-plugins.sh`, which selects the
formats available on the host, sets `LV2_PATH` to a dedicated directory, and
runs the ignored integration tests.

| Test file | Covers |
| --- | --- |
| `tests/plugin_integration.rs` | Per-format discovery, descriptor shape, load, capabilities, editor capability, latency expectations, parameter updates, state round-trip, wrong-UID rejection, corrupt-state safety, re-prepare at another rate/block size, zero-frame and silent blocks, and repeated instantiation. |
| `tests/plugin_editor.rs` | `NativePluginWindow` open/size/pump/focus, host-to-editor parameter change, editor state save/load, and reopen on macOS, Linux X11/Wayland, and Windows. |
| `tests/plugin_format_parity.rs` | Installed-plugin matrix: groups the same plugin across formats, compares native editor size and PNG content, randomizes matched parameters, renders the same clip through each format, aligns by reported latency, and writes a JSON report plus failure artifacts. Run through `scripts/test-plugin-parity.sh`. |

The format matrix is intentionally explicit about adapter gaps:

| Format | Host test | Parameters | State | Editor |
| --- | --- | --- | --- | --- |
| CLAP | yes | native units | yes | macOS, Linux X11/Wayland, Windows |
| VST3 | yes | normalized `[0, 1]` | yes | macOS, Linux X11/Wayland, Windows |
| VST2 | yes | normalized `[0, 1]` | yes | macOS, Linux X11, Windows; no Wayland |
| LV2 | yes (needs lilv + `LV2_PATH`) | native units | yes | macOS, Linux X11, Windows; Wayland UI pending |
| AU v2 | macOS, component must be installed | native units | yes | macOS |
| AU v3 | macOS, extension must be installed | native units | yes | macOS |

VST3 and VST2 currently expose normalized parameter values while CLAP, LV2,
and AU expose native units. The tests translate to each adapter's wire form
instead of hiding that difference. Host `EnumIndex` values are not yet mapped through
normalized adapters' step counts, so enum coverage uses the raw wire value.

Run the matrix manually:

```sh
cargo install cargo-truce --version 6.3.0
scripts/test-plugins.sh
NOTWIG_PLUGIN_TEST_AU3=1 scripts/test-plugins.sh   # macOS AU v3 as well
scripts/test-plugin-parity.sh                     # installed-plugin format parity
```
