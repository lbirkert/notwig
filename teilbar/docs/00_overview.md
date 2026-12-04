# Overview

Teilbar is a framework for applications whose behavior and UI are assembled
from extensions. It gives a host three things:

1. A way to discover, install, and load extension packages.
2. A typed async call model between the host and package code.
3. A host-owned UI composition model built on `UiBuilder`.

Teilbar is intentionally small. It does not know what an extension *means*. A
host defines extension points such as “editor”, “command”, “device”, or
“sidebar”; Teilbar only stores the point table, validates contracts, routes
calls, and composes UI.

## What a host provides

- Point definitions and contract traits.
- A point allowlist and host identity.
- A root UI draw callback that uses `UiBuilder`.
- Application state and policy.

## What Teilbar provides

- Package discovery, manifest validation, install/archive handling.
- Preload/load/unload lifecycle.
- Runtime registration manifests.
- Typed interface routing, tasks, and the call scheduler.
- A WASM loader today; native and browser backends are planned.
- `UiBuilder`, generic egui widgets, painter, and guest-egui panel frames.
- `cargo teilbar` for scaffolding and packaging.

## Package shape

```text
my-extension/
  Cargo.toml
  extension.json
  icon.png
  src/lib.rs
```

`extension.json` declares identity, version, ABI version, entrypoints, and
optional assets. The package contains a WASM module or native shared library
built from a normal Cargo library crate.

## Mental model

Think of Teilbar as a runtime and a renderer, not an application framework:

```text
host state ──► points and contracts ──► Teilbar runtime ──► extension tasks
                                                        └──► UiBuilder scene
```

The host owns the meaning. Teilbar owns the transport and composition.
