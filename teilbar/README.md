# Teilbar

Teilbar is a bare-metal modular application framework. It provides one thing:
**everything is an extension**.

Teilbar owns the extension runtime and the UI composition model:

- package discovery, manifests, install, and WASM loading (native and browser
  backends are next);
- extension points, typed async interfaces, tasks, host routing, and direct
  in-process dispatch;
- `UiBuilder`, the no-paint layout core, generic egui widgets, app-owned surface
  styling, and the host painter;
- guest-egui panel frames for extension-owned leaves;
- the `cargo teilbar` packaging and scaffolding tool.

Teilbar deliberately does **not** own application state, commands, undo,
documents, audio devices, project models, or an application shell. A host
defines its own points and contracts; Teilbar only routes them.

## Crates

| Crate | Purpose |
| --- | --- |
| [`teilbar`](teilbar) | Host runtime, loaders, scheduler, routing, panel host |
| [`teilbar-ext`](teilbar-ext) | Author SDK: points, typed traits, lifecycle, guest runtime, manifests |
| [`teilbar-ext-macros`](teilbar-ext-macros) | `#[teilbar_ext]`, `#[teilbar_ext_trait]`, `#[teilbar_ext_impl]` |
| [`teilbar-ui`](teilbar-ui) | `UiBuilder`, layout, widgets, painter, guest-egui panels |
| [`cargo-teilbar`](cargo-teilbar) | `cargo teilbar new/init/build/targets/package` |
| [`teilbar-example`](teilbar-example) | Example application built with the “everything is an extension” model |

## Minimal host

```rust
use teilbar::{ExtensionHost, HostConfig};

let host = ExtensionHost::load(
    std::path::Path::new("extensions"),
    &HostConfig::default(),
)?;
# Ok::<(), teilbar::ExtensionError>(())
```

A host defines its points and extension traits in its own crate. It passes the
point allowlist and config to Teilbar, then routes typed handles through the
loaded runtime.

## Minimal extension

```rust
use teilbar_ext::{ExtensionBuilder, teilbar_ext};

struct Hello;

#[teilbar_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    // Register implementations on points defined by the host.
}
```

The real example is in [`teilbar-example`](teilbar-example) and
[`docs/03_authoring.md`](docs/03_authoring.md).

## Status

Teilbar is pre-1.0 in behavior and 1.0 in package identity. The wire ABI is
`0`; it is allowed to change until the platform stabilizes. See
[`ARCHITECTURE.md`](ARCHITECTURE.md) for the runtime contract and
[`docs/05_abi_and_packaging.md`](docs/05_abi_and_packaging.md) for the ABI.

## License

MIT OR Apache-2.0.
