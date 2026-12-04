# Building and Installing

Let's package the little pack from the last chapter.

## Scaffold it

```sh
cargo install --path cargo-teilbar
cargo teilbar new my-pack --name my-pack --id com.example.my-pack
cd my-pack
```

You get a `Cargo.toml`, a `pack.json`, an `icon.png`, and three source files. The generated `lib.rs` is short:

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_HELLO);
    pack.add(EP_HELLO, || Hello);
}
```

That is where you will spend your time. The contract goes in `src/contract.rs`, the implementations in their own modules, and the wiring stays in `lib.rs`.

## Build an entrypoint

```sh
cargo teilbar build --entrypoint wasm
```

If you want a native library instead, pass a native target name. I usually build on each machine or CI job that actually has that target installed, then copy the artifacts into the same Cargo target directory before packaging. `cargo teilbar targets` lists the names I can use.

## Make the ZIP

```sh
cargo teilbar build --pack --out-dir dist
```

The CLI reads `pack.json`, finds the entrypoint binaries that are present, writes their paths into the packaged manifest, and packs everything into a ZIP. If I only want to publish one target, I say so:

```sh
cargo teilbar build --pack wasm --out-dir dist --name hello-wasm
```

I often end up with two ZIPs from the same source tree — one WASM, one native — and let the host pick whichever it can run.

## Install it

Installation belongs to the host, not the CLI. In my programs it looks like this:

```rust
use std::path::Path;
use teilbar::{ExtensionHost, HostConfig, install_pack_zip_file};

install_pack_zip_file(&extensions_dir, Path::new("dist/hello-wasm.zip"), None)?;
let host = ExtensionHost::load(&extensions_dir, &HostConfig::default())?;

for info in host.infos() {
    println!("{}: {:?}", info.id, info.status);
}
```

I keep `HostConfig` small. It can hold host-owned points and an allowlist, but my contracts live in a crate that both the host and the packs depend on. Putting ids in configuration is easy to get wrong and hard to notice until something fails at load time.

If I need to turn a pack off without deleting it, I keep a setting for it in `HostConfig::settings`. When I really want it gone, `teilbar::uninstall` removes it by id.

And that is the loop: write a contract, implement it, declare a pack, build a ZIP, install it, watch the host pick it up.
