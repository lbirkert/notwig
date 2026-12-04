# Building and Installing

## Scaffold a pack

```sh
cargo install --path cargo-teilbar
cargo teilbar new my-pack --name my-pack --id com.example.my-pack
cd my-pack
```

This writes `Cargo.toml`, `pack.json`, `icon.png`, `src/contract.rs`,
`src/hello.rs`, and `src/lib.rs`. The generated `lib.rs` contains the pack
function:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_HELLO);
    pack.add(EP_HELLO, || Hello);
}
```

## Build an entrypoint

```sh
cargo teilbar build --entrypoint wasm
```

For a native target, pass its name instead. Run this on each machine or CI job
that can produce that target, then copy the artifacts into the same Cargo
target directory.

## Package the binary

```sh
cargo teilbar build --pack --out-dir dist
```

The CLI reads `pack.json`, writes entrypoints for every artifact it finds, and
produces a ZIP. Pass target names to select a subset:

```sh
cargo teilbar build --pack wasm --out-dir dist --name hello-wasm
```

You can check supported target names with `cargo teilbar targets`.

## Install into a host

The host decides where packs live. The install API copies a ZIP into that
directory and checks its identity:

```rust
use std::path::Path;
use teilbar::{ExtensionHost, HostConfig, install_pack_zip_file};

install_pack_zip_file(&extensions_dir, Path::new("dist/hello-wasm.zip"), None)?;
let host = ExtensionHost::load(&extensions_dir, &HostConfig::default())?;

for info in host.infos() {
    println!("{}: {:?}", info.id, info.status);
}
```

`HostConfig` can declare host-owned points and an allowlist of accepted point
ids. Keep it small: put your application's contracts in a shared crate instead
of duplicating ids in configuration.

## Uninstalling

`teilbar::uninstall` removes an installed pack by id. A host may also keep
per-pack settings in `HostConfig::settings` to disable a pack without deleting
it.
