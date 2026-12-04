# Effekt

Effekt is a Rust library for hosting audio plugins through one trait surface:
CLAP, VST3, VST 2.4, LV2, Audio Unit v2/v3, and ARA. It covers scanning,
loading, audio and MIDI processing, parameters, state, latency, transport,
native editor windows, and ARA documents. It is independent of Notwig: a host
can use the umbrella crate, a single format crate, or only `effekt-core`.

Add the umbrella crate with the formats you need:

```toml
[dependencies]
effekt = { version = "0.1.0", features = ["editor"] }
```

Scan and inspect plugins:

```rust
use effekt::core::scanner::PluginScanner;
use effekt::vst3::Vst3Scanner;

let descriptors = Vst3Scanner::new().scan()?;
for descriptor in descriptors {
    println!("{} ({})", descriptor.name, descriptor.path.display());
}
# Ok::<(), effekt::core::Error>(())
```

The umbrella enables CLAP, VST3, and VST 2.4 by default. LV2, AU v2, AU v3,
native editor hosting, and ARA are opt-in. The
[repository README](https://github.com/lbirkert/notwig/blob/main/effekt/README.md)
has the full support matrix, feature table, crate list, and platform notes.
