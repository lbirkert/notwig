# Migrating Notwig to Teilbar

## Goal

Notwig should stop owning an extension system. Teilbar becomes the only runtime,
loader, scheduler, typed-interface layer, and UI composition layer. Notwig keeps
its domain: projects, tracks, clips, editing, transport, devices, commands, and
the application shell. When this is finished there is no `notwig-ext*` crate
left; every Notwig extension is a Teilbar extension.

This is a full migration, not a compatibility shim. A package built for the old
system is not expected to load.

## Why

Today Notwig and Teilbar implement the same ideas twice:

| Concern | Notwig today | Teilbar target |
| --- | --- | --- |
| Loader and ABI | `notwig-ext` discovery, WASM/native/browser loaders, ABI `10` | `teilbar::Runtime` with WASM/native sources |
| Typed interfaces | `#[notwig_ext_trait]` + `#[notwig_ext_impl]` | `#[teilbar_ext_trait]` + `ExtensionPoint` markers |
| Registration | `ExtensionBuilder`, `PreloadBuilder`, `register_extension` | `ExtensionPack` / `Runtime::add_internal` |
| Scheduling | `notwig_ext::scheduler::ExtensionRuntime` | `teilbar::scheduler::ExtensionRuntime` |
| UI tree | `notwig-ui::UiBuilder` | `teilbar-ui::UiBuilder` |
| Container | `extension.json`, `cargo-notwig-ext` | `pack.toml` source, `pack.json` in ZIP, `cargo-teilbar` |

Duplication costs maintenance and produces two incompatible extension models.
Notwig's stable docs already describe the target in
[`03_development/29_composable_application.md`](../docs/03_development/29_composable_application.md).

## Non-goals

- Rewriting Notwig's domain model. `notwig-core`, project persistence, editing,
  audio engines, and plugin adapters stay where they are.
- Keeping the old `notwig_ext_invoke` ABI. It is legacy and the host no longer
  uses it.
- Making every Notwig point sandbox-loadable. In-process trusted extensions and
  package-facing extensions use the same contracts, but a point can stay
  internal-only.

## Phase 1 — Fill the gaps in Teilbar

Teilbar must gain the pieces Notwig currently owns before Notwig can move.

### 1.1 Real-time device ABI

Notwig devices are the one part that cannot use async typed RPC. The audio
callback calls a synchronous process function on the device instance.

Add to Teilbar:

- a device extension trait with a synchronous `process` method and `DeviceSpec`-like
  descriptor, without generated handles;
- ABI exports/imports for descriptor, create, destroy, prepare, set parameter,
  process, and latency;
- a host-side device table keyed by stable device type id, populated from the
  same `PackRegistrations` route as typed interfaces;
- native and WASM entrypoint paths, with the audio-thread rule enforced by
  keeping all discovery/loading off that thread.

The device ABI stays independent of the typed-call ABI. This mirrors the
existing Notwig contract and the rule in
[`19_extension_system.md`](../docs/03_development/19_extension_system.md#45-implementation-forms).

### 1.2 Guest panel frames

Notwig still uses guest-egui panels for extension-owned device panels, audio
sub-editors, and bottom panels. Teilbar needs the same compositor:

- guest `PanelContext`, `PanelFrame`, and validation moved from
  `notwig-core::extension_panel` into `teilbar-ui::panel`;
- a `UiBuilder` guest leaf that reserves a rectangle for a panel;
- host-side frame validation and painting in `teilbar-ui`;
- `update_assets` delivery so both sides use the same fonts.

The host retrieves panels through typed traits whose methods return validated
frames; the guest never sees the host `egui::Context`.

### 1.3 Dependency solver

Teilbar's docs already define the solver
([`docs/dependency-solver.md`](../../teilbar/docs/dependency-solver.md)), but
the runtime must enforce it:

- collect `requires`, `defines`, `clears`, and `replaces` from all packs;
- check double defines, ambiguous clears, and unsatisfied requirements in a
  first pass, accumulating all errors;
- apply clears/replacements and `adds` in pack-name then call order;
- check cardinality in a second pass, accumulating all errors.

### 1.4 Host-side typed calls

`Runtime::context()` and `Runtime::block_on` already let host code call internal
extensions directly and suspend on external ones. Notwig needs a few helpers:

- a way to resolve a typed point's handles from host code without constructing
  raw `RuntimeRequest`s by hand;
- a stable mapping from Notwig point ids to `ExtensionPackConfig` namespaces.

## Phase 2 — Move the contracts

Notwig's extension traits become normal Teilbar traits. They stay in Notwig
because their parameter and return types are domain types.

| Notwig contract | Teilbar form | Notes |
| --- | --- | --- |
| `AppExtension` | `AppEp` + `App` trait | Root shell; single, composed through `UiBuilder` |
| `SidebarExtension` | `SidebarEp` + `Sidebar` | Single |
| `CommandExtension` | `CommandsEp` + `Command` | Many; descriptor + execute |
| `AudioSubEditorExtension` | `AudioSubEditorEp` | Many; returns validated panel frame |
| `BottomPanelExtension` | `BottomPanelEp` | Many, one open; returns panel frame |
| `ClipboardProvider` | `ClipboardEp` | Single, replaceable |
| `DeviceExtension` | device ABI trait | Many; real-time process |
| Custom `Echo`-style traits | unchanged pattern | Contract crate owns trait + point |

Each contract lives in a Notwig crate that depends on `teilbar-ext` and
`notwig-core`, never the reverse. Point structs use the `*Ep` suffix and
`#[teilbar_ext_point(PACK, Trait, count = ...)]`.

`notwig-ext-api` becomes a small compatibility module that re-exports Teilbar
types during the move, then is deleted.

## Phase 3 — Move the implementations

- **`notwig-ext-core` → internal pack.** Its shell, arranger, editors, panels,
  projections, and widgets are registered through one
  `Runtime::add_internal(PACK, |pack| { ... })` call in `notwig-app`.
- **`notwig-ext-devices` → pack crate.** Stock devices and the example device
  become a Teilbar extension pack with `#[teilbar_ext_pack(PACK)]`, a
  `pack.toml`, and package output through `cargo-teilbar`.
- **`notwig-ext` → deleted.** Discovery, loaders, registries, and scheduler
  are gone. `notwig-app` constructs one `teilbar::Runtime` at startup.
- **`cargo-notwig-ext` → deleted.** Scaffolding and packaging come from
  `cargo-teilbar`.
- **`notwig-ui` shrinks.** Generic layout, widgets, painting, and panel frames
  come from `teilbar-ui`; Notwig keeps only domain-specific widgets and styles.

## Phase 4 — Application wiring

`notwig-app` becomes a composition root:

1. Create `Runtime` from host points, allowlist, pack paths, and the internal
   core pack.
2. Expose one `Runtime` handle to the app. UI frames call
   `runtime.context()` + `runtime.block_on(app.draw(builder))`.
3. Commands, panels, sub-editors, clipboard, and devices are resolved through
   typed points instead of dedicated registries.
4. The extension explorer installs Teilbar ZIP packs and reloads the runtime.

The shell and core views are still ordinary code; they are registered as an
internal pack rather than being privileged by the runtime.

## Phase 5 — Tests and documentation

- Port `notwig-ext` tests to the Teilbar crates they now exercise.
- Add cross-package tests for device, command, panel, and replacement flows.
- Keep `cargo test --workspace` green in both workspaces at every step.
- Update stable docs: extension system, task runtime, composable application,
  host-owned UI, quick start, and the crate map.
- Remove stale `notwig-ext*` READMEs and the old migration plan
  [`TEILBAR.md`](TEILBAR.md).
- Update the root `AGENTS.md`, `README.md`, and CI workflows for the new crate
  layout.

## Order of execution

1. Write this plan.
2. Implement Teilbar gaps: device ABI, panel frames, dependency solver, host
   typed-call helpers. Verify with tests.
3. Move contracts and implementations, keeping both workspaces compiling after
   each crate move.
4. Rewire `notwig-app`.
5. Port tests, then docs and CI.
6. Delete the retired crates and confirm the full monorepo builds.

## Risks

- The device ABI touches the audio thread. Keep registration and loading off it
  and port the existing real-time tests unchanged where possible.
- Guest panel frames carry textures and meshes; validation must happen on the
  host before painting, as it does today.
- Point ids are currently generated from `ExtensionPackConfig`. Notwig's host
  ids (`notwig.*`) must stay stable, so Notwig's pack config id should be chosen
  to preserve them or the ids must be declared explicitly in the contract crate.
- The dependency solver rejects ambiguous clears and duplicate defines. Some
  existing Notwig core registrations may need to become replacements instead
  of additions.

## Current restructuring pass (December 2026)

The earlier phases left legacy crates and a custom renderer in place. The
following is the authoritative remaining sequence. It is executed in order and
each step must keep `cargo check --workspace --all-targets` green.

1. **Delete the legacy extension workspace.**
   - Remove `crates/notwig-ext/` entirely: `cargo-notwig-ext`, `notwig-ext-example`,
     `notwig-ext-macros`. No Notwig extension should be built with the old
     lifecycle macros.
   - Packaging comes from `cargo-teilbar`; example packs come from
     `teilbar-example`.

2. **Rename the contract crate to `notwig-ext-core`.**
   - `notwig-contracts` becomes `notwig-ext-core` and owns every core extension
     contract: point markers, typed traits, device descriptors, command/panel
     contexts, and registration helpers. All imports use `notwig_ext_core`.
   - `notwig-shell` remains the implementation crate for the built-in shell
     regions; it depends on `notwig-ext-core`, never the reverse.

3. **Put reusable UI components in `notwig-ui`.**
   - `notwig-ui` owns reusable components built exclusively on
     `teilbar_ui::UiBuilder`: layout, widgets, timeline, grid, faders, panels and
     editor chrome. No component takes `egui::Ui`.
   - Delete `notwig-legacy-ui`; it exists only to render the pre-rewrite baseline.
   - Move generic widgets from `notwig-shell`/`notwig-app` into `teilbar-ui` when
     egui already provides them (combo box, scrollbar, grid, selectable labels).
     Domain widgets (decibel fader, CPU meter) stay in Notwig.

4. **Remove `notwig-app`'s custom renderer.**
   - Delete `notwig-app/src/ui_renderer/` and `ui_builder_host.rs`.
   - Use `teilbar_ui::UiHost`/`Renderer` directly from `notwig-app`, with only
     Notwig domain adapters remaining in the app crate.

5. **Finish the UiBuilder port.**
   - Shell, command palette, settings, device panels, arranger and editors draw
     through UiBuilder regions.
   - Per-primitive baseline tests stay byte-exact; whole-frame tests use the
     graduated tolerance suite until exact parity is reached.

6. **Verify.** `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, wasm32 check, and desktop binary check.
