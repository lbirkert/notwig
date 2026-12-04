# effekt (umbrella)

**Goal:** Support a tested, large variety of different audio plugins across
all major plugin formats.

## Support matrix

Legend: ✅ Tested · ⚠️ Untested · 🚧 Planned · ❌ Not Planned

Tested means validated end-to-end with real plugins on that target. **Only
Apple Silicon is currently tested this way.** Other entries describe
implementation support, not verified test coverage. LV2 and ARA are opt-in
and are not yet part of that end-to-end coverage.

### 64-bit desktop

| Format | macOS x86_64 | macOS arm64 | Linux x86_64 | Linux arm64 | Windows x86_64 | Windows arm64 |
| --- | :---: | :---: | :---: | :---: | :---: | :---: |
| CLAP | ⚠️ | ✅ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| VST3 | ⚠️ | ✅ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| VST 2.4 | ⚠️ | ✅ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| LV2 | ⚠️ | ⚠️ | ⚠️ | ⚠️ | 🚧 | 🚧 |
| AU v2 | ⚠️ | ✅ | ❌ | ❌ | ❌ | ❌ |
| AU v3 | ⚠️ | ✅ | ❌ | ❌ | ❌ | ❌ |
| ARA | ⚠️ | ⚠️ | ⚠️ | ❌ | ⚠️ | ❌ |

### 32-bit x86 desktop

| Format | macOS x86 | Linux x86 | Windows x86 |
| --- | :---: | :---: | :---: |
| CLAP | ❌ | ⚠️ | ⚠️ |
| VST3 | ❌ | ⚠️ | ⚠️ |
| VST 2.4 | ❌ | ⚠️ | ⚠️ |
| LV2 | ❌ | ⚠️ | 🚧 |
| AU v2 | ❌ | ❌ | ❌ |
| AU v3 | ❌ | ❌ | ❌ |
| ARA | ❌ | ❌ | ❌ |

Native editor windows: macOS AppKit, Linux X11/Wayland, Windows Win32.

## About

Feature-gated umbrella crate for [**Effekt**](../README.md), a library for
hosting audio plugins.

CLAP, VST3, and VST 2.4 are enabled by default. LV2, Audio Unit v2, Audio Unit
v3, ARA, and the native editor host are opt-in. AU formats are Apple-only; LV2
needs the system `lilv-0` library.

| Feature | Default | Crate it enables | Platforms |
| --- | --- | --- | --- |
| `clap` | yes | `effekt-clap` | all desktop platforms |
| `vst3` | yes | `effekt-vst3` | all desktop platforms |
| `vst2` | yes | `effekt-vst2` | all desktop platforms |
| `lv2` | no | `effekt-lv2` | all desktop platforms with `lilv` |
| `au` | no | `effekt-au` | Apple |
| `au3` | no | `effekt-au3` | Apple |
| `editor` | no | `effekt-editor` | macOS, Linux X11, Windows |
| `ara` | no | `effekt-ara` + format ARA hooks | all desktop platforms |

## Usage

```toml
[dependencies]
effekt = "0.1.0"
```

```rust
use effekt::core::scanner::PluginScanner;
use effekt::clap::ClapScanner;
use effekt::vst2::Vst2Scanner;
use effekt::vst3::Vst3Scanner;

let clap_plugins = ClapScanner::new().scan()?;
let vst3_plugins = Vst3Scanner::new().scan()?;
let vst2_plugins = Vst2Scanner::new().scan()?;
# Ok::<(), effekt::core::Error>(())
```

To opt into LV2, Audio Unit formats, and native editor hosting:

```toml
[dependencies]
effekt = { version = "0.1.0", features = ["lv2", "au", "au3", "editor"] }
```

The `editor` feature re-exports `effekt-editor` as
`effekt::editor_window`.

## License

MIT or Apache-2.0, at your option.
