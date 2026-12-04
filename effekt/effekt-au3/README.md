# effekt-au3

Audio Unit v3 (App Extension) host implementation for [**Effekt**](../README.md),
a library for hosting audio plugins. Forked from
[truce-rack](https://github.com/truce-audio/truce-rack). Apple-only.

Filters the registry walk to v3-flagged components and forwards loading to
`effekt-au`, which handles both synchronous and asynchronous
(`AudioComponentInstantiate` with a completion block) instantiation paths. Once
the instance handle is in hand the audio + MIDI + editor surface is identical to
AUv2 — including host transport, which flows through the same
`kAudioUnitProperty_HostCallbacks` procs `effekt-au` registers. The `ara`
feature forwards to `effekt-au/ara`, so AU v3 instances expose the same
`effekt_ara::AraPlugin` implementation.

## Usage

```toml
[target.'cfg(target_vendor = "apple")'.dependencies]
effekt-core = "0.1.0"
effekt-au3 = "0.1.0"
```

```rust
use effekt_core::scanner::PluginScanner;
use effekt_au3::Au3Scanner;

let plugins = Au3Scanner::new().scan()?;
for info in &plugins {
    println!("{info}");
}
```

## License

MIT or Apache-2.0, at your option.
