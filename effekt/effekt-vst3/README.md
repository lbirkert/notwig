# effekt-vst3

VST3 host implementation for [**Effekt**](../README.md), a library for hosting
audio plugins. Forked from
[truce-rack](https://github.com/truce-audio/truce-rack). Built on the community
[`vst3`](https://crates.io/crates/vst3) crate — no Steinberg SDK submodule and
no cmake.

Implements scan, load, audio and MIDI processing, state, parameters, latency
reporting (`IAudioProcessor::getLatencySamples`), and the VST3 `IPlugView` GUI.
Host transport from `ProcessContext::transport` is translated into Steinberg's
`Vst::ProcessContext`. Parameter updates are sent both to the edit controller
and to the audio processor through `ProcessData::inputParameterChanges`, which
is required when a plugin uses a separate controller class. Activation queries
the plugin's audio buses, configures the main input/output bus as stereo,
deactivates auxiliary buses, and supplies one `AudioBusBuffers` entry per bus
(including empty entries for inactive buses).

With the optional `ara` feature, scan marks audio classes that have a matching
`ARA Main Factory Class`, and `Vst3Plugin` implements `effekt_ara::AraPlugin`.
The ARA 1 `ARAVST3::IPlugInEntryPoint` and ARA 2 `IPlugInEntryPoint2` COM
interfaces are declared in pure Rust, so no Steinberg C++ SDK is required.

## Usage

```toml
[dependencies]
effekt-core = "0.1.0"
effekt-vst3 = { version = "0.1.0", features = ["ara"] }
```

```rust
use effekt_core::scanner::PluginScanner;
use effekt_vst3::Vst3Scanner;

let plugins = Vst3Scanner::new().scan()?;
for info in &plugins {
    println!("{info}");
}
```

## License

MIT or Apache-2.0, at your option.
