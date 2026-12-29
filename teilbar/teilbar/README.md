# teilbar

Host runtime for the Teilbar extension platform.

## Purpose

`teilbar` builds in-process extension packs into one catalog of direct Rust trait
implementations, owns the shared `StateStore`, validates pack declarations, and
exposes the runtime to the host application. It defines no extension points and
no domain types.

## Usage

```rust
use teilbar::{Runtime, RuntimeConfig};

let runtime = Runtime::builder(RuntimeConfig::default())
    .add_internal(PACK, build_pack)
    .with_state(AppState::default())
    .build()?;

let cx = runtime.context();
cx.extension(SomePoint).run(&cx)?;
```

Extensions run in the same process and are called synchronously; there is no
WASM loader, native shared-library loader, or call scheduler. See
[`docs/in-process.md`](docs/in-process.md) for the trade-off.

## Modules

| Module | Contents |
| --- | --- |
| `runtime` | `Runtime`, `RuntimeBuilder`, internal pack registration, validation |
| `teilbar_ext` | Re-export of the extension SDK |

## License

MIT OR Apache-2.0.
