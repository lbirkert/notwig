# cargo-teilbar

The `cargo teilbar` command for scaffolding, building, and packaging Teilbar
extensions.

## Commands

```sh
cargo teilbar new my-extension
cargo teilbar init
cargo teilbar build --entrypoint wasm
cargo teilbar build --package --out-dir dist
cargo teilbar targets
```

The generic template lives in this crate. It generates a working extension with
a contract point, a typed trait, a load-phase registration, and an
`extension.json` manifest.

## Package layout

```text
my-extension/
  Cargo.toml
  extension.json
  icon.png
  src/lib.rs
  src/contract.rs
  src/hello.rs
```

## Targets

`wasm`, `macos-aarch64`, `macos-x86_64`, `linux-x86_64`, `linux-aarch64`,
`windows-x86_64`, and `windows-aarch64`.

## License

MIT OR Apache-2.0.
