# cargo-teilbar

This crate contains the `cargo teilbar` utility for
scaffolding, building, and packing Teilbar extension packs.

## Commands

```sh
cargo teilbar new my-extension
cargo teilbar init
cargo teilbar build --entrypoint wasm
cargo teilbar build --pack --out-dir dist
cargo teilbar targets
```

The generic template lives in this crate. It generates a bare bones extension
pack with one extension point, a single implementation and an
`pack.json` manifest.

TODO: rework conventions on extension pack structure.

## Package layout

```text
my-extension/
  Cargo.toml
  pack.json
  icon.png
  src/lib.rs
  src/contract.rs
  src/hello.rs
```

## Targets

These targets are supported by `cargo teilbar build`:

`wasm`, `macos-aarch64`, `macos-x86_64`, `linux-x86_64`, `linux-aarch64`,
`windows-x86_64`, and `windows-aarch64`.

## License

MIT OR Apache-2.0.
