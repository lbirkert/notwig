# teilbar

Host runtime and loader for the Teilbar extension platform.

## Purpose

`teilbar` discovers extension packages, validates manifests, loads WASM modules,
owns the typed-call scheduler, resolves extension points, delivers UI assets,
and hosts panel frames. It defines no extension points and no domain types.

## Usage

```rust
use teilbar::{ExtensionHost, HostConfig};

let host = ExtensionHost::load(
    std::path::Path::new("extensions"),
    &HostConfig::default(),
)?;
# Ok::<(), teilbar::ExtensionError>(())
```

A host defines its own points and contracts, passes a `HostConfig` with the
point allowlist, and uses `teilbar-ext` on the extension side.

## Modules

| Module | Contents |
| --- | --- |
| `host` | `ExtensionHost`, `HostConfig`, load/routing |
| `discovery` | package directory scan and entrypoint selection |
| `archive` / `install` | ZIP validation, install, uninstall |
| `scheduler` | host-global sequential call stack |
| `call_state` | guest host-call queue and target table |
| `abi` | WASM instance lifecycle and host imports |

## Status

WASM loading is implemented. Native shared-library and browser loaders are the
next step. The wire ABI is `0`; there is no compatibility guarantee yet.

## License

MIT OR Apache-2.0.
