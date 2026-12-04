# Teilbar crate structure

Status: implementation started. Documentation, crate scaffold, the generic UI
layer, the extension SDK, the host loader, the CLI, and the example application
exist in `crates/teilbar/`. The project is currently a nested workspace,
excluded from the root workspace because the root is being changed concurrently.

Teilbar is bare metal: extension loading/hosting plus the `UiBuilder` UI layer.
It has no built-in extension points, no application shell, and no audio domain
types. Notwig imports Teilbar directly; there is no `notwig-ext-api` adapter.

## Implementation status

Done in the first pass:

- `crates/teilbar/` is a self-contained nested workspace with
  `teilbar`, `teilbar-ext`, `teilbar-ext-macros`, `teilbar-ui`,
  `cargo-teilbar`, and `teilbar-example`.
- `teilbar-ui` contains the copied `UiBuilder`, no-paint layout, widgets,
  painter, `UiHost`, and guest-egui panel frame bridge.
- `teilbar-ext` contains the domain-free SDK, guest runtime, typed traits,
  lifecycle, manifest/target/index/config, ABI helpers, and ABI `0`.
- `teilbar` loads a WASM package, validates manifests, runs preload/load,
  reads registrations, and routes typed calls through the scheduler.
- `cargo-teilbar` generates a compiling generic extension and packages it.
- `teilbar-example` runs an “everything is an extension” GUI with its own
  points and region extensions.
- A generated package was built to WASM, installed, loaded, and called through
  the host in a smoke test.

Next:

- Native shared-library and browser loaders.
- Point allowlist enforcement in the host is implemented; host-declared points
  still need a public registration API.
- UI asset delivery is wired end-to-end: the host serializes `UiAssets`, calls
  `ExtensionHost::update_ui_assets`, the guest decodes it, and
  `teilbar-ui::update_assets` configures the guest layout engine. Asset updates
  use a larger fuel budget than ordinary calls because rebuilding the guest
  font atlas is expensive.
- The Notwig cutover.

## 1. Settled decisions

| Decision | Choice |
| --- | --- |
| Scope | Extension loading/hosting (ABI) + `UiBuilder`; egui only |
| Built-in points | None. Hosts and packages declare points at runtime |
| Hosting | Teilbar owns discovery, package install, native/WASM/browser loading, scheduler, call table, routing, panel hosts |
| Guest runtime | Teilbar SDK: one guest runtime and macro set; packages are portable across Teilbar hosts |
| Package format | Teilbar owns `extension.json`, target matching, archive/install, and the CLI |
| Cross-package points | A package may declare a point in preload; another package implements it by depending on the defining contract crate. The runtime owns the merged point registry; duplicates are reported |
| Custom ABI | Deferred. Device/DSP and other host-specific exports are not a Teilbar v1 feature |
| UI paths | `UiBuilder` + egui painter **and** guest-egui panel frames |
| UI state | Teilbar-ui owns the host-owned `UiHost` state: input, actions, focus, scroll, text |
| Widgets | All generic egui widgets belong in Teilbar UI; audio visuals stay in `notwig-ui` |
| Root composition | No root point. The host defines its root draw point and draw method names |
| Rename | Hard rename `notwig_*` to `teilbar_*` for crates, macros, and wire symbols |
| ABI version | Reset to `0`; `notwig_*` symbols are hard-cut to `teilbar_*`; no compatibility guarantee yet |
| Manifest | Keep `extension.json`; no host/ABI/point hints yet |
| Workspace | Like `effekt`: a self-contained project directory inside the Notwig repo |
| License/version | MIT OR Apache-2.0; independent crate version 1.0.0 |
| Migration | Same monorepo; Notwig depends on the local path; rename first, then extract runtime/loading, then UI, then tests |
| Independence | No `notwig-*` dependency in Teilbar crates is sufficient proof |

## 2. Workspace layout

```text
crates/teilbar/
  README.md
  ARCHITECTURE.md
  LICENSE-MIT
  LICENSE-APACHE
  NOTICE
  teilbar/                 # host runtime + loader (library)
  teilbar-ext/             # extension SDK: points, typed traits, guest runtime,
                           # wire protocol, manifests, lifecycle
  teilbar-ext-macros/      # proc macros for teilbar-ext
  teilbar-ui/              # UiBuilder, layout, widgets, painter, guest egui panels
  cargo-teilbar/           # cargo teilbar binary and generic template
```

There is no `teilbar-core` crate. The host crate is named `teilbar`; the author
SDK is `teilbar-ext`. This matches the agreed naming and avoids a third name for
the same layer.

## 3. Crate graph

```text
                   teilbar-ext-macros
                           ▲
                           │ (proc-macro)
cargo-teilbar ──► teilbar-ext ◄── teilbar-ui
                   ▲   ▲             ▲
                   │   └─────────────┘
                   │        (ui/panel features)
                teilbar ──────────────┘
               (host/loader)
```

Rules:

- `teilbar-ui` is the lowest UI crate. It depends only on `egui`, `emath`, and
  `serde`. It does not know extension traits, loaders, or application types.
- `teilbar-ext` is the author SDK and shared wire layer. It depends on
  `teilbar-ui` through `ui`/`panel` features and on `teilbar-ext-macros`.
- `teilbar-ext` has no host loading, `wasmtime`, `libloading`, browser runtime,
  or application state.
- `teilbar` is the host. It depends on `teilbar-ext` and `teilbar-ui`; it never
  depends on a Notwig crate.
- `cargo-teilbar` depends on `teilbar-ext` with `default-features = false` so
  the packaging tool does not pull egui or host loaders.
- No crate in this graph depends on `notwig-core`, `notwig-app`,
  `notwig-project`, `notwig-engine`, `notwig-shell`, or `notwig-ext`.

## 4. Crate specifications

### 4.1 `teilbar-ui`

Purpose: the generic egui UI toolkit and composition model.

Owns:

- `UiBuilder`, `UiInput`, `UiAction`, responses, widget metadata, focusables.
- `ui_layout`: `UiNode`, `UiKind`, `PlacedNode`, `Scene`, `TextMeasurer`,
  measure/place, scroll, grid, stack.
- All generic egui widgets: label, button, checkbox, radio, slider, drag value,
  text edit, combo/dropdown, scroll area, tooltip, menu, popup, window, modal,
  progress, separator, spinner, area, panel, grid, resize handle, and the rest
  of the egui widget surface.
- `Theme`, `palette`, and the default generic visual tokens.
- `UiAssets` (font bytes, families, theme snapshot, scale, version).
- `UiHost`: the host-owned state object. It captures a `UiInput` snapshot,
  persists active id/focus/scroll/text state, runs a root draw callback, and
  drains actions.
- Guest-egui panels: private `egui::Context` ownership, `PanelFrame` /
  `PanelInput` wire values, mesh/texture validation, texture-id remapping,
  action validation, and the guest frame bridge.
- Host-side paint: the egui `Renderer` for a placed `Scene`, text reshaping,
  theme application, and parity tooling.

Suggested module layout:

```text
teilbar-ui/src/
  lib.rs
  prelude.rs
  ui_builder.rs
  ui_layout/
    mod.rs
    layout.rs
    placer.rs
    tree.rs
  widgets/
    mod.rs
    basic.rs
    text.rs
    numeric.rs
    containers.rs
    menus.rs
    windows.rs
  palette.rs
  theme.rs
  assets.rs
  host.rs          # UiHost, host-owned UI state
  paint/           # feature "paint"
    mod.rs
    renderer.rs
    text.rs
    parity.rs
  panel/           # feature "panel"
    mod.rs
    wire.rs
    guest.rs
    validate.rs
    bridge.rs
```

Features:

| Feature | Default | Enables |
| --- | --- | --- |
| `widgets` | yes | Generic widget library |
| `panel` | yes | Guest-egui context/frame bridge and validation |
| `paint` | no | Host painter, text shaping, `UiHost` painting |
| `full` | no | `widgets + panel + paint` |

`teilbar-ui` must not depend on `teilbar-ext`, extension points, loaders, or
anything named `notwig`. If a type needs `ExtensionError`, it does not belong
here; define a UI-local error or let the host adapter convert.

### 4.2 `teilbar-ext`

Purpose: the author-facing SDK, the shared wire protocol, and the guest runtime.

Owns:

- `ExtensionPoint<T>`, `Cardinality`, `ExtensionTrait`, `ExtensionInstance`,
  `CoreExtensionRegistry`, `ExtensionContext`.
- `Task`, `Cx`, `HostCalls`, `TaskPoll`, host-call futures, bitcode RPC.
- `ExtensionError`, `RegistrationError`, registration descriptors.
- Lifecycle: `PreloadBuilder`, `ExtensionBuilder`, `UnloadContext`.
- Guest runtime: `Extension` with point registration, typed instances, task
  storage, and host-call transport.
- Wire/runtime types: `RuntimeRequest`, `RuntimeResponse`, `ExtensionError`.
- Package metadata: `ExtensionManifest`, `ExtensionInclude`, entrypoints, target
  matching, index/config/status types.
- ABI helpers: heap, `DeviceStore`-style handle storage (generic only), checked
  pointer/offset helpers, status values, packed pointers.
- Re-exports: `teilbar-ext-macros` and, behind `ui`, `teilbar-ui`
  (`UiBuilder`, `UiInput`, `UiAction`, `UiAssets`, `PanelFrame`).

Suggested module layout:

```text
teilbar-ext/src/
  lib.rs
  prelude.rs
  abi/
    mod.rs
    heap.rs
    store.rs
    pointers.rs
    status.rs
  extension_point.rs
  registry.rs
  rpc.rs
  task.rs
  runtime.rs
  lifecycle.rs
  registration.rs
  manifest.rs
  config.rs
  index.rs
  target.rs
  status.rs
  extension.rs        # guest runtime
  ui.rs               # re-exports behind feature "ui"
  panel.rs            # re-exports teilbar_ui::panel behind feature "panel"
```

Features:

| Feature | Default | Enables |
| --- | --- | --- |
| `macros` | yes | Re-export `teilbar-ext-macros` |
| `ui` | yes | Re-export `teilbar-ui` builder/input/action/assets |
| `panel` | yes | Re-export `teilbar-ui` panel frame types and guest bridge |
| `full` | no | `macros + ui + panel` |

For data-only guests, use `default-features = false`; the crate then carries
only the manifest, wire, point, RPC, and lifecycle surface.

### 4.3 `teilbar-ext-macros`

Purpose: proc-macro expansion. No runtime dependency.

Owns:

- `#[teilbar_ext(preload/load/unload)]` ABI exports.
- `#[teilbar_ext_trait]` typed-interface trait lowering and handle generation.
- `#[teilbar_ext_impl]` dispatch generation for data and UI implementations.

Suggested module layout:

```text
teilbar-ext-macros/src/
  lib.rs
  expand/
    mod.rs
    load.rs
  trait_macro.rs
  impl_macro.rs
  hash.rs
```

Generated symbols use the `teilbar_*` prefix. There is no compatibility alias
for `notwig_*`; the rename is a hard cut. The macro crate never depends on
`teilbar-ext` (that would be a cycle); it emits paths to `::teilbar_ext`.

### 4.4 `teilbar`

Purpose: the host runtime and loader. It is what an application embeds.

Owns:

- `ExtensionHost`: load, reload, unload, infos, points, targets.
- `HostConfig` / `HostIdentity`: core extension id/name, index defaults, point
  allowlist, load settings.
- Discovery, manifest validation, archive extraction, installation.
- Native, WASM, and browser loaders.
- Host-global scheduler: `Frame` stack, call table, `process` loop.
- Host call state and host-call imports.
- Typed routing: implementation targets, active single implementation,
  generation tracking, duplicate/contract validation.
- Generic panel host: routes panel frames through `teilbar-ui::panel`.
- The deferred custom-ABI seam: an opaque loaded-runtime handle that lets a host
  call non-Teilbar exports. See §8.
- Re-exports of shared types from `teilbar-ext` and `teilbar-ui` behind
  features, so a host can depend on `teilbar` only.

Suggested module layout:

```text
teilbar/src/
  lib.rs
  prelude.rs
  host.rs
  config.rs
  discovery.rs
  archive.rs
  install.rs
  loader/
    mod.rs
    native.rs
    wasm.rs
    web.rs
  scheduler.rs
  call_state.rs
  host_runtime.rs
  panel.rs
  routing.rs
  raw.rs             # deferred custom-ABI access
  error.rs
```

Features:

| Feature | Default | Enables |
| --- | --- | --- |
| `native` | yes | `wasmtime` loader (non-wasm targets) |
| `web` | no | Browser loader (`js-sys`, `wasm-bindgen`, `web-sys`) |
| `ui` | yes | Re-export `teilbar-ui` |
| `panel` | yes | Generic panel host + guest frame routing |
| `paint` | yes | Re-export `teilbar-ui::paint` |
| `full` | no | All of the above |

The default set is the agreed "everything including browser", but `native` and
`web` dependencies must be target-gated: `wasmtime`/`libloading` must not be
compiled for `wasm32`, and the browser bindings must not leak into desktop
builds. Keep both features enabled by default and select the target-specific
dependency blocks in `Cargo.toml`.

### 4.5 `cargo-teilbar`

Purpose: the `cargo teilbar` command.

Owns:

- `new` / `init`: scaffold a generic Teilbar extension.
- `build`: build one target artifact.
- `targets`: list target ids/triples.
- `package`: assemble the installed ZIP layout.
- Target detection, manifest transformation (`includes` removal, entrypoint
  insertion), and error reporting.

Suggested module layout:

```text
cargo-teilbar/src/
  main.rs
  lib.rs
  scaffold.rs
  build.rs
  package.rs
  target.rs
  manifest.rs
  error.rs
cargo-teilbar/templates/
  generic/
    Cargo.toml
    extension.json
    src/lib.rs
    icon.png
```

Binary and package name: `cargo-teilbar` (so `cargo teilbar ...` works). The
generic template lives inside this crate. It depends on `teilbar-ext` with
`default-features = false` for manifest/target types.

Host-specific templates are not Teilbar policy. A host can ship a template
directory and pass it to `cargo teilbar new --template <path>`; Notwig's
template lives in the Notwig side (§5).

## 5. Notwig-side structure

`notwig-ext-api` is deleted. There is no pass-through adapter. Notwig imports
Teilbar directly, and Notwig's own extension layer lives in `notwig-ext`.

```text
crates/notwig-ui/           # audio visuals on top of teilbar-ui
crates/notwig-ext/          # Notwig points, contracts, device/DSP host policy
crates/notwig-shell/        # renamed from notwig-ext-core; application shell
crates/notwig-ext-devices/  # bundled device package
crates/notwig-ext-example/  # example package
crates/notwig-app/          # application composition
crates/notwig-core/         # domain types (kept)
```

### 5.1 `notwig-ui`

Additive layer over `teilbar-ui`:

- Depends on `teilbar-ui` and re-exports its builder/widgets.
- Owns audio-focused visuals: knob, fader, meter, waveform, audio palette
  constants, device-panel helpers.
- Does not own a second generic widget set or a second generic palette.

### 5.2 `notwig-ext`

Notwig's extension layer. It is not a generic adapter; it is the Notwig product
surface built on Teilbar. It has two feature groups:

| Feature | Default | Owns |
| --- | --- | --- |
| `contracts` | yes | Notwig points (`EP_NOTWIG_*`), `DeviceExtension`, `CommandExtension`, `AudioSubEditorExtension`, `BottomPanelExtension`, `AppExtension`, `SidebarExtension`, `ArrangerExtension`, `ClipboardProvider`, Notwig boundary types |
| `host` | no | Device/DSP ABI, device factories, command lowering/undo policy, panel/sub-editor routing, Notwig host integration |

Suggested layout:

```text
notwig-ext/src/
  lib.rs
  prelude.rs
  points.rs
  device.rs
  command.rs
  audio_editor.rs
  audio_editor_bottom_panel.rs
  bottom_panel.rs
  clipboard.rs
  app.rs
  sidebar.rs
  arranger.rs
  contracts/           # feature "contracts"
  host/                # feature "host"
    mod.rs
    device_abi.rs
    device_factory.rs
    command_host.rs
    panel_host.rs
    sub_editor_host.rs
  templates/notwig/    # cargo teilbar template for Notwig packages
```

Dependencies:

- `contracts`: `notwig-core`, `teilbar-ext`, `teilbar-ui`; no `teilbar` host,
  no `wasmtime`, no loading.
- `host`: adds `teilbar`, `notwig-engine` if device processing needs it, and the
  device ABI implementation.
- Packages (`notwig-ext-devices`, `notwig-ext-example`) use
  `default-features = false, features = ["contracts"]`.
- `notwig-app` uses `features = ["host"]`.

Notwig `extension_*` domain types stay in `notwig-core` where they are already
domain types. Generic wire types currently parked there
(`extension_panel::{panel_frame, geometry, cursor}` and `extension_target`) move
to Teilbar and are re-exported from `notwig-core` only during the transition.

### 5.3 `notwig-shell`

Renamed from `notwig-ext-core`. It is the application shell: regions, views,
intents, runtime projections, app shell composition. It depends on
`notwig-ext` (`contracts`), `notwig-ui`, and `teilbar-ui`. It does not own
extension loading.

### 5.4 `notwig-app`

Composes the application. It depends on:

- `teilbar` (`full` or target-selected features) for loading/hosting.
- `notwig-ext` (`host`) for Notwig device/command/panel policy.
- `notwig-shell`, `notwig-ui`, `notwig-core`, `notwig-engine`, etc.

`notwig-app::ui_renderer` moves into `teilbar-ui::paint`; the app keeps only the
host-specific composition and window glue.

### 5.5 `cargo-notwig-ext`

Retire it. `cargo teilbar` owns scaffolding and packaging. Notwig packages use
the Notwig template shipped under `notwig-ext/templates/notwig`. If a wrapper is
needed during the transition, keep it as a thin alias only; do not duplicate
packaging logic.

## 6. Feature matrix summary

| Crate | Default | Main opt-outs |
| --- | --- | --- |
| `teilbar-ui` | `widgets`, `panel` | `paint` is host-only; `default-features = false` for layout-only |
| `teilbar-ext` | `macros`, `ui`, `panel` | `default-features = false` for data-only guests/manifest/CLI |
| `teilbar-ext-macros` | none | proc-macro only |
| `teilbar` | `native`, `ui`, `panel`, `paint` | add `web` on `wasm32`; drop `ui/paint` for headless hosts |
| `cargo-teilbar` | none | always manifest/target only |

Minimum useful builds:

- Data-only guest: `teilbar-ext` with `default-features = false`.
- UI extension package: `teilbar-ext` with `ui` + `panel`.
- Headless host: `teilbar` with `native`/`web` only, no `ui`.
- Full app: `teilbar` with defaults.

## 7. Dependency and architecture rules

1. No Teilbar crate may depend on a Notwig crate.
2. `teilbar-ui` may not depend on `teilbar-ext` or `teilbar`.
3. `teilbar-ext` may not depend on `teilbar`.
4. `teilbar-ext-macros` may not depend on `teilbar-ext`.
5. `cargo-teilbar` may not depend on `teilbar` or `teilbar-ui` by default.
6. Only `teilbar` may depend on `wasmtime`, `libloading`, `js-sys`,
   `wasm-bindgen`, and `web-sys`.
7. `notwig-ui` depends on `teilbar-ui`; `notwig-shell` depends on both;
   `notwig-ext` contracts depend on `teilbar-ext`.
8. Domain types (`DeviceSpec`, `CommandEffect`, `Clipboard`, `TimeMus`, curves)
   never appear in Teilbar crates.

Add a CI check using `cargo metadata` or `cargo tree` that fails on a forbidden
edge. Since independence does not need an external demo, this check is the
proof.

## 8. Deferred custom ABI seam

Teilbar v1 does not expose a formal custom-ABI API. Notwig still needs device
and DSP exports, so the host must retain an escape hatch:

- `teilbar` returns a loaded extension with an opaque runtime handle:
  - native: access to the `libloading::Library` / symbol lookup;
  - WASM: access to the `wasmtime::Instance` / typed export lookup;
  - browser: access to the instantiated WebAssembly exports.
- The handle is unstable and documented as temporary.
- `notwig-ext::host` uses it to implement `notwig_device_*` calls and device
  panel drawing.
- When Teilbar gains a custom ABI module system, this handle becomes the
  implementation detail behind it. Do not let Notwig call it from application
  code.

This preserves the "bare metal, no custom ABI yet" decision without dropping
Notwig device support during the refactor.

## 9. Points, contracts, and routing

- `teilbar-ext` defines `ExtensionPoint<T>` and the typed contract machinery.
  It defines no built-in points.
- `teilbar` owns the loaded point table. During preload, packages declare points.
  The host merges declarations, validates package-id prefixes and the host
  allowlist, and reports duplicates.
- A package that declares a point ships a contract crate. An implementing
  package depends on that crate for the Rust trait. Teilbar only carries the
  point id, structural hash, and ABI version.
- `teilbar` resolves typed targets and owns the active-implementation policy for
  single points.
- Load order is not a dependency graph in v1. Preload runs for all enabled
  packages before load, so point declarations are known. Ordering/dependencies
  are deferred.

## 10. Migration mapping

| Current | Target |
| --- | --- |
| `notwig-ui` generic modules | `crates/teilbar/teilbar-ui` |
| `notwig-ui` audio visuals | stays `crates/notwig-ui`, now depends on `teilbar-ui` |
| `notwig-app::ui_renderer` | `teilbar-ui::paint` |
| `notwig-ext-api` generic modules | `crates/teilbar/teilbar-ext` |
| `notwig-ext-api` Notwig points/contracts | `crates/notwig-ext` (`contracts` feature) |
| `notwig-ext-macros` | `crates/teilbar/teilbar-ext-macros` |
| `notwig-ext` generic host modules | `crates/teilbar/teilbar` |
| `notwig-ext` device/command/panel policy | `crates/notwig-ext` (`host` feature) |
| `cargo-notwig-ext` | `crates/teilbar/cargo-teilbar` |
| `notwig-ext-core` | `crates/notwig-shell` |
| `notwig-core::extension_panel::{panel_frame, geometry, cursor}`, `extension_target` | `teilbar-ui::panel` / `teilbar-ext`, re-exported during transition |
| `notwig-core::extension_command/audio/bottom` domain types | stay in `notwig-core` |
| `notwig-ext-devices`, `notwig-ext-example` | stay; depend on `notwig-ext` `contracts` |

## 11. Migration sequence

The agreed order is: rename, then runtime/loading, then UI, then tests.

### Step 1 — Mechanical rename in place

- Rename crates: `notwig-ext-api` → `teilbar-ext`,
  `notwig-ext-macros` → `teilbar-ext-macros`, `notwig-ext-core` →
  `notwig-shell`.
- Rename macro attributes: `#[notwig_ext]` → `#[teilbar_ext]`,
  `#[notwig_ext_trait]` → `#[teilbar_ext_trait]`,
  `#[notwig_ext_impl]` → `#[teilbar_ext_impl]`.
- Rename generated ABI symbols: `notwig_*` → `teilbar_*`.
- Reset the numeric ABI version to `0`; this is a name and version break.
  Every package is rebuilt against the new SDK.
- Leave host point ids (`notwig.*`) alone; they belong to Notwig.
- Leave `extension.json` unchanged and add no hints.

### Step 2 — Extract runtime/loading

- Create `crates/teilbar/teilbar` and move the generic host modules from
  `notwig-ext`: discovery, archive/install, loaders, scheduler, call state,
  host runtime, routing, generic panel host.
- Leave Notwig device/command/panel policy in `crates/notwig-ext`.
- Move generic SDK modules from the renamed `teilbar-ext` into the new crate
  boundary; leave Notwig points/contracts in `notwig-ext`.
- Add the opaque runtime handle for the deferred device ABI.
- Repoint `notwig-app` to `teilbar` and `notwig-ext` (`host`).

### Step 3 — Extract UI

- Move generic `notwig-ui` modules and the painter into `teilbar-ui`.
- Move guest-egui panel frames, contexts, validation, and `UiHost` into
  `teilbar-ui`.
- Reduce `notwig-ui` to the additive audio-visual layer.
- Repoint `notwig-shell`, `notwig-ext`, and `notwig-app`.

### Step 4 — Tests and docs

- Move tests with their modules; add cross-package point tests and the
  architecture/dependency test.
- Update `notwig-shell` imports after the rename.
- Write `crates/teilbar/README.md` and `ARCHITECTURE.md` (after code, per the
  agreed "move first, docs after").
- Retire `cargo-notwig-ext`.

## 12. Open decisions

1. **Notwig contracts home.** The plan puts Notwig points/contracts in
   `notwig-ext` with a `contracts` feature. The alternative is `notwig-core`
   plus `notwig-shell`; that avoids a Notwig extension crate but makes package
   dependencies heavier and adds UI traits to the domain crate.
2. **Custom ABI design.** Deferred. The opaque runtime handle is the temporary
   seam; replace it with ABI modules later.
3. **Browser loader.** The `web` feature is opt-in until the browser loader is
   implemented. The default `teilbar` build is native + UI.
4. **Native library loader.** WASM loading is implemented. Native shared
   libraries are the next backend; `libloading` is removed from the default
   feature set until then.
5. **`paint`/`panel` split.** They live in `teilbar-ui` as features now. If the
   parity painter becomes large, split `teilbar-ui-paint` later.
6. **Notwig cutover.** Notwig still uses its existing crates. The next milestone
   is repointing `notwig-ext`, `notwig-ext-core`/`notwig-shell`, and
   `notwig-app` at Teilbar.

## 13. Verification

- `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` in the root workspace.
- Feature builds: `teilbar-ext` data-only; `teilbar-ext` UI;
  `teilbar-ui` layout-only; `teilbar` headless/native/web; `teilbar` full.
- `cargo tree -p teilbar`, `-p teilbar-ext`, `-p teilbar-ui` contain no
  `notwig-*` package.
- Cross-package point test: package A declares a point, package B implements it,
  runtime reports duplicates and rejects bad prefixes.
- Guest-egui panel test: guest context, frame validation, texture remap, host
  composite.
- `UiHost` headless test: input snapshot, active/focus/scroll persistence,
  action draining, parent/child resize.
- Notwig device/DSP/command/panel/clipboard integration tests still pass.
- `cargo teilbar new/build/package` produces a loadable package.
