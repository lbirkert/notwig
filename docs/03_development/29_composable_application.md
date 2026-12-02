# Composable Application

Status: design and migration sketch. Nothing on this page is implemented yet
except the points marked as existing.

This page defines the target where every user-visible part of Notwig is resolved
through an extension point. The built-in application is the `notwig.core` /
`Notwig Core` extension: it registers the default implementation of every point
in code. Package extensions can add implementations, decorate a region, or
replace a single-provider part where the policy allows. The extension system
itself is documented in [`Extension System`](19_extension_system.md).

## 1. What "everything is an extension" means

- **One composition model.** The shell, arranger, sidebars, editors, transport,
  project services, and platform adapters are all looked up by an
  `ExtensionPoint<T>`. The app composes the resolved set; it does not call a
  hardcoded render function per region.
- **The core extension is an extension.** `notwig.core` registers ordinary
  implementations. It is built in, always active, and cannot be uninstalled or
  disabled. It appears in the Extensions tab like any other extension.
- **Two audiences, one registry.** A point may be in-process only (trusted code,
  rich Rust types) or package-facing (stable trait id, bitcode RPC, bounded
  snapshots, validated frames). "Everything is an extension" does not mean every
  part is sandbox-loadable or exposed to WASM.
- **Replace vs extend.** Single-provider regions (`notwig.arranger`,
  `notwig.info_sidebar`, ...) can be replaced. Normal customization should use
  the fine-grained points the region exposes, not a wholesale replacement.
- **Dependency order.** Points depend on other points, never the reverse. The
  composition root resolves dependencies first, then the point that consumes
  them.

The lower-layer rules in [`Architecture`](00_architecture.md) still hold:
`notwig-core` has no I/O or UI, `notwig-ui` emits intents instead of mutating
the document, and real-time DSP stays on the dedicated device ABI.

## 2. Composable parts

Arrows mean "depends on / resolves". Green nodes already exist today; the rest
are proposed by this migration.

```mermaid
flowchart TB
  classDef exists fill:#d7f5dd,stroke:#2e7d32,color:#12351a;
  classDef builtin fill:#e8eefc,stroke:#3557b7,color:#16224a;

  Shell["EP notwig.shell"]:::builtin
  AppBar["EP notwig.app_bar"]:::builtin
  TopBar["EP notwig.top_bar"]:::builtin
  Status["EP notwig.status_bar"]:::builtin
  Sidebar["EP notwig.info_sidebar"]:::builtin
  Arranger["EP notwig.arranger"]:::builtin
  Bottom["EP notwig.bottom_panel"]:::exists
  Overlays["EP notwig.overlays"]:::builtin
  Dialogs["EP notwig.dialogs"]:::builtin

  Shell --> AppBar
  Shell --> TopBar
  Shell --> Status
  Shell --> Sidebar
  Shell --> Arranger
  Shell --> Bottom
  Shell --> Overlays
  Shell --> Dialogs

  AppBar --> Project["EP notwig.project"]
  AppBar --> Commands["EP notwig.commands"]:::exists

  TopBar --> Transport["EP notwig.transport"]
  TopBar --> Meter["EP notwig.meter"]
  TopBar --> Dsp["EP notwig.dsp_analysis"]
  TopBar --> Settings["EP notwig.settings"]

  Status --> Editors["EP notwig.editor_host"]
  Status --> Sidebar

  Sidebar --> Selection["EP notwig.selection"]
  Sidebar --> Clipboard["EP notwig.clipboard"]:::exists
  Sidebar --> InfoTrack["EP notwig.info.track"]
  Sidebar --> InfoDevice["EP notwig.info.device"]
  Sidebar --> InfoClip["EP notwig.info.clip"]
  Sidebar --> InfoTime["EP notwig.info.time"]
  Sidebar --> InfoFiles["EP notwig.info.files"]

  Arranger --> Lanes["EP notwig.lanes"]
  Arranger --> Headers["EP notwig.track_headers"]
  Arranger --> Timeline["EP notwig.timeline"]
  Arranger --> ClipView["EP notwig.clip_view"]
  Arranger --> ClipTools["EP notwig.clip_tools"]
  Arranger --> DropTargets["EP notwig.drop_targets"]
  Arranger --> Selection
  Arranger --> Editing["EP notwig.editing"]
  Arranger --> Clipboard
  Arranger --> Commands
  Arranger --> Automation["EP notwig.automation"]

  Lanes --> Lane["EP notwig.lane"]
  Headers --> Header["EP notwig.track_header"]
  Timeline --> Grid["EP notwig.snap"]
  Timeline --> Ruler["EP notwig.ruler"]
  Timeline --> Playhead["EP notwig.playhead"]
  Timeline --> Loop["EP notwig.loop"]

  Bottom --> EditorHost["EP notwig.editor_host"]
  EditorHost --> DeviceEditor["EP notwig.device_editor"]
  EditorHost --> MidiEditor["EP notwig.midi_editor"]
  EditorHost --> AudioEditor["EP notwig.audio_editor"]
  EditorHost --> AutomationEditor["EP notwig.automation_editor"]

  DeviceEditor --> Devices["EP notwig.devices"]:::exists
  DeviceEditor --> DevicePanel["EP notwig.device_panel"]
  DeviceEditor --> DeviceBrowser["EP notwig.device_browser"]

  AudioEditor --> SubEditor["EP notwig.audio_editor.sub_editor"]:::exists
  AudioEditor --> Editing
  AudioEditor --> Clipboard
  MidiEditor --> Editing
  MidiEditor --> Clipboard
  AutomationEditor --> Automation
  AutomationEditor --> Editing

  Editing --> Clipboard
  Editing --> Commands
  Transport --> AudioBackend["EP notwig.audio_backend"]
  Transport --> Engine["engine process"]
  Devices --> Engine
  Project --> Storage["EP notwig.project.storage"]
  Project --> Recovery["EP notwig.recovery"]
  Settings --> SettingsPage["EP notwig.settings.page"]

  Overlays --> Notifications["EP notwig.notifications"]
  Overlays --> Recovery
  Overlays --> Render["EP notwig.render"]
  Dialogs --> Settings
  Dialogs --> Render
  Dialogs --> ProjectPicker["EP notwig.project_picker"]
  Dialogs --> Help["EP notwig.help"]
  Dialogs --> Explorer["EP notwig.extension_explorer"]

  Theme["EP notwig.theme"]:::builtin --> Widgets["EP notwig.widgets"]:::builtin
  Shell --> Theme
  Arranger --> Widgets
  Sidebar --> Widgets
  Bottom --> Widgets
  Dialogs --> Widgets
```

### 2.1 Shell and sidebars

For `notwig.arranger` and `notwig.info_sidebar` to be replaceable *and*
extendable, each region owns a small surface of sub-points. A replacement does
not have to reimplement every interaction; it resolves the same sub-points.

```mermaid
flowchart LR
  Shell["notwig.shell"] --> Region["one region point"]
  Region --> Decorator["decorator / overlay points"]
  Region --> Content["content points"]
  Region --> Interaction["gesture / menu / tool points"]
  Region --> Service["service points"]
  Content --> Base["core default implementation"]
  Decorator --> Package["package implementation"]
```

### 2.2 Arranger

```mermaid
flowchart TB
  A["notwig.arranger"]
  A --> L["notwig.lanes"]
  A --> H["notwig.track_headers"]
  A --> T["notwig.timeline"]
  A --> C["notwig.clip_view"]
  A --> X["notwig.clip_tools"]
  A --> D["notwig.drop_targets"]
  A --> S["notwig.selection"]
  A --> E["notwig.editing"]
  A --> B["notwig.clipboard"]
  A --> M["notwig.commands"]
  A --> U["notwig.automation"]

  L --> LK["notwig.lane<br/>audio / instrument / group / ..."]
  H --> HK["notwig.track_header<br/>per track kind"]
  H --> HM["notwig.track_header.menu"]
  T --> TG["notwig.snap"]
  T --> TR["notwig.ruler"]
  T --> TP["notwig.playhead"]
  T --> TL["notwig.loop"]
  C --> CM["notwig.clip.midi"]
  C --> CA["notwig.clip.audio"]
  C --> CU["notwig.clip.automation"]
  X --> XM["notwig.clip_tool<br/>move / trim / split / duplicate / ..."]
  D --> DA["notwig.drop_target<br/>asset / device / track / plugin"]
```

`notwig.lanes` is the layout of lane rows; `notwig.lane` is the per-track-kind
content. `notwig.track_headers` is the header column; `notwig.track_header` is
one track kind. Clip drawing, clip gestures, drop handling, and context menus
are independent so a package can add one without replacing the arranger.

### 2.3 Editors

```mermaid
flowchart TB
  EH["notwig.editor_host"]
  EH --> DE["notwig.device_editor"]
  EH --> ME["notwig.midi_editor"]
  EH --> AE["notwig.audio_editor"]
  EH --> UE["notwig.automation_editor"]

  DE --> DV["notwig.devices"]
  DE --> DP["notwig.device_panel"]
  DE --> DB["notwig.device_browser"]
  AE --> SE["notwig.audio_editor.sub_editor"]
  AE --> ED["notwig.editing"]
  AE --> CB["notwig.clipboard"]
  ME --> ED
  ME --> CB
  UE --> AU["notwig.automation"]
  UE --> ED

  DP --> DPK["notwig.device_panel.<kind>"]
  SE --> SEK["notwig.audio_editor.sub_editor.<id>"]
```

The editor host is the one open bottom surface. Each editor is a
single-provider point with its own many-provider content points, so users can
add a device view, an audio sub-editor, or an automation tool without replacing
the host.

## 3. Extension point catalog

The count column is the point's numeric `maxCount`: `0` means unbounded, `1`
means replace-in-place, and `N` bounds decorators. "Exposes" lists the points a
component resolves for its own content, so a replacement can stay small.

### 3.1 Shell and layout

| Point | Default core implementation | Count | Depends on | Exposes |
| --- | --- | --- | --- | --- |
| `notwig.shell` | App shell and frame | 1 | every region | — |
| `notwig.app_bar` | Title/project bar + FILE menu | 1 | project, commands | `notwig.app_bar.menu` |
| `notwig.top_bar` | Transport toolbar | 1 | transport, meter, dsp, settings, commands | `notwig.top_bar.item` |
| `notwig.status_bar` | Editor toggles + status | 1 | editor_host, info_sidebar | `notwig.status_bar.item` |
| `notwig.info_sidebar` | Contextual inspector | 1 | selection, clipboard | `notwig.info.*` |
| `notwig.overlays` | Notifications, crash, audio-lost, render progress | many | notifications, recovery, render | `notwig.overlay` |
| `notwig.dialogs` | Settings, render, picker, help, DSP, explorer | many | those dialogs | — |

### 3.2 Arranger

| Point | Default core implementation | Count | Depends on | Exposes |
| --- | --- | --- | --- | --- |
| `notwig.arranger` | Central arranger | 1 | lanes, headers, timeline, clip_view, clip_tools, drop_targets, selection, editing, clipboard, commands, automation | all sub-points |
| `notwig.lanes` | Lane row layout | 1 | lane | `notwig.lane` |
| `notwig.lane` | Per-track-kind lane | many (one per kind) | track, clip_view | — |
| `notwig.track_headers` | Header column | 1 | track_header | `notwig.track_header` |
| `notwig.track_header` | Per-track-kind header | many (one per kind) | selection, commands | `notwig.track_header.menu` |
| `notwig.timeline` | Ruler, beat strip, playhead, loop | 1 | snap, ruler, playhead, loop | — |
| `notwig.snap` | Adaptive/manual snap | 1 | — | `notwig.snap.level` |
| `notwig.ruler` | Bar/beat ruler | 1 | transport | `notwig.ruler.marker` |
| `notwig.playhead` | Playhead | 1 | transport | — |
| `notwig.loop` | Loop range/handles | 1 | transport | — |
| `notwig.clip_view` | Clip drawing | many (one per payload) | — | `notwig.clip.<payload>` |
| `notwig.clip_tools` | Gesture dispatch | many | selection, editing, snap | `notwig.clip_tool` |
| `notwig.drop_targets` | Drag/drop resolution | many | editing, devices | `notwig.drop_target` |
| `notwig.selection` | Selection model | 1 | — | `notwig.selection.filter` |
| `notwig.editing` | Shared edit algebra + lowering | 1 | clipboard, commands | `notwig.edit.operation` |
| `notwig.automation` | Lane/curve model | 1 | editing | `notwig.automation.tool` |

### 3.3 Editors and devices

| Point | Default core implementation | Count | Depends on | Exposes |
| --- | --- | --- | --- | --- |
| `notwig.editor_host` | Active bottom surface | 1 | editors | `notwig.bottom_panel` |
| `notwig.device_editor` | Device chain | 1 | devices, device_panel, device_browser | `notwig.device_panel` |
| `notwig.midi_editor` | MIDI note editor | 1 | editing, clipboard | `notwig.midi_editor.tool` |
| `notwig.audio_editor` | Audio clip editor | 1 | editing, clipboard, sub-editor | `notwig.audio_editor.sub_editor` (exists) |
| `notwig.automation_editor` | Automation editor | 1 | automation, editing | `notwig.automation_editor.tool` |
| `notwig.devices` (exists) | Device specs/DSP/panels | many | — | — |
| `notwig.device_panel` | Per-device panel | many | devices | `notwig.device_panel.<kind>` |
| `notwig.bottom_panel` (exists) | Built-in editor panels + packages | many, one open | editor_host | — |

### 3.4 Services, windows, and primitives

| Point | Default core implementation | Count | Depends on | Exposes |
| --- | --- | --- | --- | --- |
| `notwig.commands` (exists) | Built-in command catalog | many | editing | — |
| `notwig.clipboard` (exists) | Structured clipboard | 1 | — | — |
| `notwig.transport` | Play/stop/record/loop controller | 1 | audio_backend | `notwig.transport.clock` |
| `notwig.audio_backend` | CPAL / WebAudio / offline | 1 | — | `notwig.audio_input` |
| `notwig.project` | Project document lifecycle | 1 | storage, recovery | — |
| `notwig.project.storage` | Native bundle / OPFS | 1 or many | — | — |
| `notwig.recovery` | Autosave + session lock | 1 | project.storage | — |
| `notwig.settings` | Settings window | 1 | settings.page | `notwig.settings.page` |
| `notwig.extension_explorer` | Extensions tab | 1 | extension manager | `notwig.extension_explorer.action` |
| `notwig.render` | Render mixdown | 1 | project, transport | `notwig.render.format` |
| `notwig.meter` | Track/device/master meters | many | transport | — |
| `notwig.dsp_analysis` | DSP load window | 1 | transport | — |
| `notwig.notifications` | Toasts and notification window | many | — | — |
| `notwig.theme` | Palette and font setup | 1 | — | `notwig.theme.token` |
| `notwig.widgets` | Shared controls and layout | many | theme | — |

### 3.5 Future package-facing points

These remain outside the core, but the model leaves room for them:
`notwig.clip_launcher`, `notwig.scenes`, `notwig.grid`, `notwig.note_fx`,
`notwig.modulation`, `notwig.collaboration`, and additional plugin-format
points under `notwig.plugin_host`.

## 4. Numeric `maxCount`

Every point carries one numeric `maxCount`; `0` means unbounded. `1` is the
replace-in-place case (the current `Single`), `N` is a bounded many point, and
`0` is the current `Many`.

Proposed shape:

```rust
pub struct ExtensionPoint<T: ?Sized> {
    id: &'static str,
    max_count: usize,
    hash: Option<u64>,
    abi_version: Option<u32>,
    marker: PhantomData<fn() -> T>,
}
```

- `CoreExtensionRegistry::register` checks
  `max_count != 0 && implementations.len() >= max_count` and returns a new
  `RegistryError::MaxCount { point, max_count }` instead of storing the
  implementation.
- A `max_count` of `1` replaces the existing implementation (or rejects when the
  registration policy is add-only); it no longer needs an active-selection map.
- The point descriptor carries `max_count`, so package preload can reject an
  over-subscribed point before code runs.
- A bounded many point can expose a small number of decorators without becoming
  a single-provider point.
- The numeric form replaces `Cardinality::Many`/`Single`; `many`/`single`
  constructors are convenience shorthands for `max_count = 0` / `max_count = 1`.

The core extension implementations live in `notwig-ext-core` (views and
widgets), generic drawing lives in `notwig-ui`, and services and composition
live in `notwig-app`. There is no separate crate per core extension yet; the
fixed `notwig.core` owner is a manifest over those in-process implementations.

## 5. Core extension visibility

`Notwig Core` becomes a real entry in the extension list:

- It is always installed and enabled; uninstall and disable are unavailable.
- It is owned by the fixed `notwig.core` id, and its contributions are the
  built-in implementations of the points above.
- The Extensions tab shows one built-in card with its contributed points and
  counts. Package cards keep the existing install/update/uninstall actions.
- Resolution treats core as the fallback: a package may replace a single point
  only if the host policy allows it; ignoring the package falls back to core.
- Load order and replacement edges are deterministic and recorded in the
  manifest, not inferred from directory order.

## 6. Migration order

1. **Registry surface.** Add `maxCount`, enforce it in registration and
   descriptors, and cover it with registry tests.
2. **Core as a manifest.** Represent built-in contributions as a
   `notwig.core` registration manifest and show it in the Extensions tab as
   built in and not uninstallable.
3. **Shell regions.** Introduce `notwig.shell` and the region points, move the
   app bar, top bar, status bar, and overlays behind them with core defaults.
4. **Arranger and sidebar.** Move the arranger and info sidebar behind their
   points, then add the fine-grained sub-points one category at a time
   (timeline, lanes, clip view, clip tools, headers, inspector sections).
5. **Editors.** Route the bottom-surface editors through `notwig.editor_host`
   and the per-editor points; keep the existing sub-editor and bottom-panel
   contracts.
6. **Services.** Move transport, project storage, recovery, audio backend, and
   plugin hosts behind in-process points. Package exposure is decided per point
   and gets a stable trait id only when it is safe and useful.
7. **Docs and tests.** Update the author guide and add headless render tests for
   each new region and interaction point.

Each step must keep the existing behavior and tests passing; the shell can
resolve a point and still call the current function until that region is
migrated.
