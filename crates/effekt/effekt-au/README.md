# effekt-au

Audio Unit v2 host implementation for [**Effekt**](../README.md), a library
for hosting audio plugins. Forked from
[truce-rack](https://github.com/truce-audio/truce-rack). Apple-only and pure
Rust on top of the `objc2` ecosystem (`objc2-audio-toolbox`,
`objc2-core-audio-types`) — no C++ wrapper or bridging header.

Implements scan, load (both `AudioComponentInstanceNew` and async
`AudioComponentInstantiate` for AU v3-flagged components), audio and MIDI
processing, latency reporting (`kAudioUnitProperty_Latency`), and the AUv2
Cocoa view behind the format-agnostic `effekt-core` traits.

Host transport from `ProcessContext::transport` is exposed through the AU host
callbacks (`kAudioUnitProperty_HostCallbacks`).

With the optional `ara` feature, the loader queries the private `'AraF'`
factory and `'AraE'` role-aware binding properties (both validated with the
`'Ara!'` magic token), and `AuPlugin` implements `effekt_ara::AraPlugin`.
AU v3 instances loaded through `effekt-au3` use the same `AuPlugin` and
therefore the same ARA support.

## Usage

```toml
[target.'cfg(target_vendor = "apple")'.dependencies]
effekt-core = "0.1.0"
effekt-au = { version = "0.1.0", features = ["ara"] }
```

```rust
use effekt_core::scanner::PluginScanner;
use effekt_au::AuScanner;

let plugins = AuScanner::new().scan()?;
for info in &plugins {
    println!("{info}");
}
```

## License

MIT or Apache-2.0, at your option.
