# effekt-clap

CLAP host implementation for [**Effekt**](../README.md), a library for hosting
audio plugins. Forked from
[truce-rack](https://github.com/truce-audio/truce-rack). Pure Rust on top of
`clap-sys`.

Implements scan, load, audio and MIDI processing, state, parameters, latency
reporting through the optional `clap.latency` extension, and the CLAP GUI
extension behind the format-agnostic `effekt-core` traits.
Host transport from `ProcessContext::transport` is passed through as a
`clap_event_transport`. Every plugin receives a real `clap_host` with the
standard host-extension surface, which plugins such as nih-plug require during
construction.

With the optional `ara` feature, the scanner marks plugins whose CLAP feature
list advertises `ara:supported` / `ara:required`, and `ClapPlugin` implements
`effekt_ara::AraPlugin` through the `org.ara-audio.ara.pluginextension/2`
extension (plus the draft-compatible id).

## Usage

```toml
[dependencies]
effekt-core = "0.1.0"
effekt-clap = { version = "0.1.0", features = ["ara"] }
```

```rust
use effekt_core::scanner::PluginScanner;
use effekt_clap::ClapScanner;

let plugins = ClapScanner::new().scan()?;
for info in &plugins {
    println!("{info}");
}
```

## License

MIT or Apache-2.0, at your option.
