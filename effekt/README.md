# Effekt

**A library for hosting audio plugins.**

**Goal:** Support a tested, large variety of different audio plugins across
all major plugin formats.

## Support matrix

Legend: ✅ Tested · ⚠️ Untested · 🚧 Planned · ❌ Not Planned. `x64` means `x86_64`.

Tested means validated end-to-end with real plugins on that target. **Only
Apple Silicon is currently tested this way.** Other entries describe
implementation support, not verified test coverage. LV2 and ARA are opt-in
and are not yet part of that end-to-end coverage.

| Format | macOS x64 | macOS arm64 | macOS x86 | Linux x64 | Linux arm64 | Linux x86 | Windows x64 | Windows arm64 | Windows x86 |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| CLAP | ⚠️ | ✅ | ❌ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| VST3 | ⚠️ | ✅ | ❌ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| VST 2.4 | ⚠️ | ✅ | ❌ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ |
| LV2 | ⚠️ | ⚠️ | ❌ | ⚠️ | ⚠️ | ⚠️ | 🚧 | 🚧 | 🚧 |
| AU v2 | ⚠️ | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| AU v3 | ⚠️ | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| ARA | ⚠️ | ⚠️ | ❌ | ⚠️ | ❌ | ❌ | ⚠️ | ❌ | ❌ |

Native editor windows: macOS AppKit, Linux X11/Wayland, Windows Win32.

Effekt is a Rust audio-plugin host with one trait surface for CLAP, VST3,
VST 2.4, LV2, Audio Unit v2/v3, and ARA. It covers scanning, loading, audio and
MIDI processing, parameters, state, latency, transport, native editor windows,
and ARA documents.

Effekt is developed in the Notwig repository, but its crates do not depend on
Notwig. Another host can use the umbrella crate, a single format crate, or only
`effekt-core`.

## Quick start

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
native editor hosting, and ARA are opt-in features. To keep the dependency
graph small, depend on a per-format crate directly.

Run the included examples from the Effekt workspace root:

```sh
cargo run -p effekt --example scan
cargo run -p effekt --example load
```

To check only the Effekt crates, select their packages explicitly:

```sh
cargo check -p effekt -p effekt-core -p effekt-editor --all-targets
```

## Crates

| Crate | Purpose |
| --- | --- |
| [`effekt`](effekt) | Umbrella crate with feature-gated re-exports |
| [`effekt-core`](effekt-core) | Format-agnostic traits, buffers, events, transport |
| [`effekt-editor`](effekt-editor) | Native editor windows, idle pump, parameter polling, PNG capture |
| [`effekt-clap`](effekt-clap) | CLAP host |
| [`effekt-vst3`](effekt-vst3) | VST3 host |
| [`effekt-vst2`](effekt-vst2) | VST 2.4 host |
| [`effekt-lv2`](effekt-lv2) | LV2 host (needs system `lilv-0`) |
| [`effekt-au`](effekt-au) | Audio Unit v2 host (Apple platforms) |
| [`effekt-au3`](effekt-au3) | Audio Unit v3 host (Apple platforms) |
| [`effekt-ara`](effekt-ara) | ARA host runtime, document graph, and providers |

## Platform notes

Native editor windows use AppKit on macOS, X11 or Wayland via `winit` on Linux,
and Win32 via `winit` on Windows. Editor PNG capture uses AppKit bitmaps, X11
`GetImage`, and Win32 `PrintWindow`; Wayland capture is not implemented.

Linux editor hosting selects X11 or Wayland at runtime. Set
`EFFEKT_PLUGIN_EDITOR_BACKEND=auto|x11|wayland` or use `WindowHostOptions`.
Wayland passes a `wl_surface` to CLAP and the VST3 Wayland platform type. Full
VST3 `IWaylandFrame` parent surfaces and LV2 Wayland UI selection are still
pending; such plugins may require X11/XWayland. Editor PNG capture is X11-only.

## Feature summary

| Feature | Default | Enables | Platforms |
| --- | --- | --- | --- |
| `clap` | yes | `effekt-clap` | all desktop platforms |
| `vst3` | yes | `effekt-vst3` | all desktop platforms |
| `vst2` | yes | `effekt-vst2` | all desktop platforms |
| `lv2` | no | `effekt-lv2` | all desktop platforms with `lilv` |
| `au` | no | `effekt-au` | Apple |
| `au3` | no | `effekt-au3` | Apple |
| `editor` | no | `effekt-editor` | macOS, Linux X11, Windows |
| `ara` | no | `effekt-ara` + format ARA hooks | all desktop platforms |

## Testing

Installed-plugin cross-format parity runs through the wrappers in `scripts/`:

```sh
./scripts/test-plugin-parity.sh --quick --no-gui
```

```powershell
powershell -ExecutionPolicy Bypass -File scripts\test-plugin-parity.ps1 -Quick -NoGui
```

CI runs the same checks in `linux-effekt-plugin-parity` and
`windows-effekt-plugin-parity`.

## Documentation

The [Effekt book](https://notwig.lbirkert.com/effekt/) is built from
[`docs/`](docs/) with mdBook. Install `mdbook` and `mdbook-mermaid-ssr`, then run
`mdbook build` from this directory. Mermaid diagrams render to SVG during the
build; in containers or CI, set `CHROME=../notwig/scripts/chrome-no-sandbox` to
disable the browser sandbox. `docs/theme/mermaid.css` keeps the inline SVGs
readable in dark themes.

## Design

The core traits are `PluginScanner`, `PluginCore`, `Plugin<S>`, and
`PluginEditor`. Format crates translate their native ABI into those traits.
The umbrella crate only re-exports feature-selected formats, so a host can mix
formats without juggling independent dependency versions.

`effekt-editor` is format-agnostic. It opens one outer native window,
attaches the plugin view, pumps the UI, polls parameters, saves/restores state,
processes editor-monitor audio, and captures the window contents for tests. It
has no Notwig dependency.

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for layer boundaries, threading, and
lifetime rules.

## Publishing

The crates share the `0.1.0` version and are published in dependency order:
`effekt-core`, `effekt-ara`, `effekt-clap`, `effekt-vst3`, `effekt-vst2`,
`effekt-lv2`, `effekt-au`, `effekt-au3`, `effekt-editor`, then `effekt`.

## Lineage

Effekt began from [truce-rack](https://github.com/truce-audio/truce-rack) and
keeps a compatible trait shape. It is not affiliated with truce-audio.
Compared with upstream, Effekt adds plugin latency in the core trait, a
first-class VST 2.4 host, ARA hosting, and a reusable native editor-window
crate with Linux X11 and Windows Win32 support.

## License

The host crates are MIT or Apache-2.0, at your option. The VST 2.4 ABI
declarations and host implementation are original to Effekt and use the same
dual license. Attribution to the original VST2 authors is preserved in
[`NOTICE`](NOTICE).

The ARA bridge fork vendored in `effekt-ara/src/bridge` is MIT OR Apache-2.0;
ARA API specification and generated ABI provenance remains Apache-2.0. See
[`NOTICE`](NOTICE) for details.

VST is a registered trademark of Steinberg Media Technologies GmbH. Effekt is
independent of Steinberg and is not endorsed by it.
