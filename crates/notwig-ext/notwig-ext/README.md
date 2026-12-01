# notwig-ext

Extension discovery, loading, and runtime hosting.

## Purpose

`notwig-ext` scans the user extensions directory (and browser packages), loads
WASM or trusted native extension modules, and exposes device specs, DSP
processors, commands, audio sub-editors, bottom panels, and panel hosts to the
app. It never renders UI and never depends on `notwig-ui`.

Package-side typed RPC dispatch is not exported yet; typed handles and
dispatchers are implemented in `notwig-ext-api` and ready for that host wiring.

## Owns

- Manifest discovery and target selection.
- WASM module compilation and native shared-library loading.
- Extension ABI calls: describe, create, prepare, set parameter, process, note
  events, latency, and panel frames.
- Trust/limits, budgets, and host imports.
- `ExtensionPanelHost`, which owns one UI-side extension instance per device and
  returns a validated `PanelFrame` for the UI to composite.

## Module map

| Module | Responsibility |
| --- | --- |
| `abi.rs` | Native WASM host facade: engine setup and re-exports |
| `abi/instance.rs` | WASM instantiation, lifecycle exports, registration manifest, and per-call fuel reset |
| `abi/memory.rs` | Guest linear-memory reads/writes and packed result decoding |
| `abi/host.rs` | `notwig.host.log/notify` imports with bounded text copies |
| `archive.rs` | ZIP and file-tree manifest validation with safe relative paths |
| `bottom_panel.rs` | Host-side drawer for extension-rendered bottom panels |
| `compiled.rs` | Loaded extension registry and contribution lookup |
| `contributions.rs` | Runtime registration resolution shared by native and browser hosts |
| `device.rs` | Device factory and WASM/native audio processors |
| `discovery.rs` | Extension directory scan and entrypoint selection |
| `error.rs` | `ExtensionError` type and WASM error helper |
| `host.rs` | `ExtensionHost` load orchestration and public queries |
| `install.rs` | ZIP install/uninstall with staging and backup |
| `instance.rs` | Backend-neutral extension instance wrapper |
| `native.rs` | Native shared-library loading and raw export calls |
| `panel.rs` | Host-side drawer for extension device panels |
| `sub_editor.rs` | Host-side drawer for extension audio sub-editors |
| `wire.rs` | `AbiStatus` decoding and parameter wire conversion shared by all backends |
| `web/mod.rs` | Browser host module wiring |
| `web/compiled.rs` | Browser loaded-package registry and contribution lookup |
| `web/device.rs` | Browser device factory and WASM audio processor |
| `web/host.rs` | `WebExtensionHost` package loading and public queries |
| `web/package.rs` | Browser package construction from validated archives |
| `web/panel.rs` | Browser host-side device-panel drawer |
| `web/sub_editor.rs` | Browser host-side audio sub-editor drawer |
| `web/bottom_panel.rs` | Browser host-side bottom-panel drawer |
| `web/instance/mod.rs` | Browser WASM instance and export lookups |
| `web/instance/host.rs` | JS host object and bounded `log/notify` glue |
| `web/instance/memory.rs` | Browser typed-array memory access |
| `ui_host.rs` | Host-owned UI builder sessions, nested child frames, rollback, and operation budgets |
| `web/instance/abi.rs` | Browser exported ABI calls |
| `web/instance/status.rs` | Browser JS error conversion |

## Does not own

- Device UI drawing or texture/mesh compositing (see `notwig-ui`).
- Project state or command application (see `notwig-app`/`notwig-core`).

See [`docs/02_extensions/`](../../../docs/02_extensions/) for authoring and
packaging.
