# Teilbar architecture

Teilbar is a bare-metal extension runtime plus a UI composition layer. It has no
application shell, no domain model, and no built-in extension points.

## Layers

```text
host application
  └── teilbar                 host runtime, loaders, scheduler, routing, panels
        ├── teilbar-ext       author SDK, guest runtime, wire protocol, manifests
        │     ├── teilbar-ext-macros
        │     └── teilbar-ui
        └── teilbar-ui        UiBuilder, layout, widgets, painter, guest panels
```

`teilbar-ui` is the lowest layer and has no dependency on the extension system.
`teilbar-ext` is the guest/author side. `teilbar` is the host side. The CLI and
the example application sit above them.

## Dependency rules

1. No Teilbar crate depends on an application crate.
2. `teilbar-ui` does not depend on `teilbar-ext` or `teilbar`.
3. `teilbar-ext` does not depend on `teilbar`.
4. `teilbar-ext-macros` does not depend on `teilbar-ext`.
5. `cargo-teilbar` uses `teilbar-ext` with `default-features = false`.
6. Only `teilbar` depends on `wasmtime`, `js-sys`, `wasm-bindgen`, and
   `web-sys`. `libloading` returns when the native backend lands.
7. Domain types never enter Teilbar. A host defines its own traits and points.

## Everything is an extension

Teilbar has no privileged application object. A host defines one or more points
and registers implementations. The host itself can be an extension: the example
application registers its shell, header, sidebar, and content as implementations
of its own points. The runtime does not distinguish “core” from “package”; both
use the same point, registration, and typed-call machinery.

## Extension points

`ExtensionPoint<T>` is a typed key: stable id, cardinality, and an optional
structural contract hash and ABI version. Teilbar ships no built-in points.

- A host declares points in its own contract crate.
- A package may declare points during `preload`.
- Another package implements a point by depending on the defining contract
  crate and registering an implementation during `load`.
- The runtime owns the merged point table. Duplicate ids and conflicting
  contracts are reported as load failures.
- Package-declared point ids must be prefixed with the package id.
- The host provides an allowlist of accepted point ids.

## Lifecycle

```mermaid
flowchart LR
  A[Scan package directories] --> B[Parse manifests]
  B --> C[Preload: declare points]
  C --> D[Load: register implementations]
  D --> E[Read registration manifest]
  E --> F[Validate points and contracts]
  F --> G[Publish routes]
  G --> H[Call typed interfaces]
  H --> I[Unload on drop]
```

`load` is required. `preload` is required when the package declares points.
`unload` is optional. Preload runs for every enabled package before any load
phase, so point declarations are known before implementations are collected.

## Typed calls and tasks

Every typed interface method is async. The trait macro lowers it to an
object-safe task-returning method. A call serializes a bitcode request, enqueues
a host call, and suspends the caller. The host scheduler runs the callee task,
stores the reply, and resumes the caller.

Rules:

- The host owns the execution stack.
- A guest task returns `Pending` only after enqueuing exactly one call.
- Calls are strict LIFO; there is no spawn, cancellation, timer, or parallel
  call.
- The scheduler runs on the host load/UI thread, never on an audio callback.

## UI model

Teilbar has two UI paths:

1. **UiBuilder.** The host-owned `UiHost` captures a `UiInput` snapshot and
   invokes a root draw callback. Extensions build owned `UiBuilder` trees,
   compose children with `child()` and `add()`, and return the builder. Teilbar
   paints the placed scene with egui.
2. **Guest egui panels.** A guest owns a private `egui::Context`, draws a
   panel, and returns a validated `PanelFrame` with tessellated meshes, texture
   deltas, and actions. Teilbar composites the frame into a rectangle reserved
   by a `UiBuilder` guest leaf.

`UiHost` owns active/focus/scroll/text state. Extensions do not receive host
pointers or the host `egui::Context`.

There is no root point in Teilbar. The host defines its own root draw point and
its own draw method names.

## Threading

- Discovery, loading, routing, typed calls, and UI frames run on the host
  load/UI thread.
- Extension installation and uninstallation are off the UI thread.
- Teilbar does not run extension code on an audio thread. Host-specific
  real-time ABIs are outside Teilbar v1; see
  [`docs/05_abi_and_packaging.md`](docs/05_abi_and_packaging.md).

## ABI

The wire ABI version is `0`. Teilbar owns the `teilbar_*` exports and imports.
Packages declare `api_version: 0` in `extension.json`. The ABI is allowed to
change until the platform stabilizes; there is no compatibility guarantee yet.

## Failure model

- A discovery failure becomes an extension status entry, not a process abort.
- A manifest, preload, or load failure marks that package failed and leaves the
  rest of the host usable.
- A typed call error surfaces as `ExtensionError` to the caller.
- A child UI draw error discards only that child; the parent builder stays
  valid.
- A root UI error aborts the frame.
