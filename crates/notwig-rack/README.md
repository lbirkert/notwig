# notwig-rack

Cross-format audio-plugin hosting for Rust, with native editor windows, plugin
latency, state, parameters, transport, and ARA support behind one set of traits.

`notwig-rack` is a self-contained project inside the Notwig repository and
Cargo workspace. Notwig uses it, but the API and the crates do not depend on
Notwig; another host can use the umbrella crate, a single format crate, or only
`notwig-rack-core`.

The project started from [truce-rack](https://github.com/truce-audio/truce-rack)
and keeps a compatible trait shape. It is not affiliated with truce-audio.

## Quick start

Add the umbrella crate with the formats you need:

```toml
[dependencies]
notwig-rack = { path = "crates/notwig-rack/notwig-rack", features = ["editor"] }
```

Scan and inspect plugins:

```rust
use notwig_rack::core::scanner::PluginScanner;
use notwig_rack::vst3::Vst3Scanner;

let descriptors = Vst3Scanner::new().scan()?;
for descriptor in descriptors {
    println!("{} ({})", descriptor.name, descriptor.path.display());
}
# Ok::<(), notwig_rack::core::Error>(())
```

The umbrella enables CLAP, VST3, and VST 2.4 by default. LV2, AU v2, AU v3,
native editor hosting, and ARA are opt-in features. To keep the dependency
graph small, depend on a per-format crate directly.

Run the included examples from the repository root:

```sh
cargo run -p notwig-rack --example scan
cargo run -p notwig-rack --example load
cargo check --workspace --all-targets
```

To check only the rack project, select its packages explicitly, for example:

```sh
cargo check -p notwig-rack -p notwig-rack-core -p notwig-rack-editor --all-targets
```

## Crates

| Crate | Purpose |
| --- | --- |
| [`notwig-rack`](notwig-rack) | Umbrella crate with feature-gated re-exports |
| [`notwig-rack-core`](notwig-rack-core) | Format-agnostic traits, buffers, events, transport |
| [`notwig-rack-editor`](notwig-rack-editor) | Native editor windows, idle pump, parameter polling, PNG capture |
| [`notwig-rack-clap`](notwig-rack-clap) | CLAP host |
| [`notwig-rack-vst3`](notwig-rack-vst3) | VST3 host |
| [`notwig-rack-vst2`](notwig-rack-vst2) | VST 2.4 host |
| [`notwig-rack-lv2`](notwig-rack-lv2) | LV2 host (needs system `lilv-0`) |
| [`notwig-rack-au`](notwig-rack-au) | Audio Unit v2 host (Apple platforms) |
| [`notwig-rack-au3`](notwig-rack-au3) | Audio Unit v3 host (Apple platforms) |
| [`notwig-rack-ara`](notwig-rack-ara) | ARA host runtime, document graph, and providers |

## Platform support

| Area | macOS | Linux | Windows |
| --- | --- | --- | --- |
| CLAP | yes | yes | yes |
| VST3 | yes | yes | yes |
| VST 2.4 | yes | yes | yes |
| LV2 | yes (needs `lilv`) | yes (needs `lilv`) | not validated |
| AU v2 / AU v3 | yes | — | — |
| Native editor windows | AppKit | X11 or Wayland via `winit` | Win32 via `winit` |
| Editor PNG capture | AppKit bitmap | X11 `GetImage` only | GDI `PrintWindow` |

Linux editor hosting selects X11 or Wayland at runtime. Set
`NOTWIG_PLUGIN_EDITOR_BACKEND=auto|x11|wayland` or use `WindowHostOptions`.
Wayland passes a `wl_surface` to CLAP and the VST3 Wayland platform type. Full
VST3 `IWaylandFrame` parent surfaces and LV2 Wayland UI selection are still
pending; such plugins may require X11/XWayland. Editor PNG capture is X11-only.

## Feature summary

| Feature | Default | Enables | Platforms |
| --- | --- | --- | --- |
| `clap` | yes | `notwig-rack-clap` | all desktop platforms |
| `vst3` | yes | `notwig-rack-vst3` | all desktop platforms |
| `vst2` | yes | `notwig-rack-vst2` | all desktop platforms |
| `lv2` | no | `notwig-rack-lv2` | all desktop platforms with `lilv` |
| `au` | no | `notwig-rack-au` | Apple |
| `au3` | no | `notwig-rack-au3` | Apple |
| `editor` | no | `notwig-rack-editor` | macOS, Linux X11, Windows |
| `ara` | no | `notwig-rack-ara` + format ARA hooks | all desktop platforms |

## Design

The core traits are `PluginScanner`, `PluginCore`, `Plugin<S>`, and
`PluginEditor`. Format crates translate their native ABI into those traits.
The umbrella crate only re-exports feature-selected formats, so a host can mix
formats without juggling independent dependency versions.

`notwig-rack-editor` is format-agnostic. It opens one outer native window,
attaches the plugin view, pumps the UI, polls parameters, saves/restores state,
processes editor-monitor audio, and captures the window contents for tests. It
is useful without Notwig and has no Notwig dependency.

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for layer boundaries, threading, and
lifetime rules.

## Differences from upstream truce-rack

- Package, library, and module names use the `notwig-rack` prefix.
- Plugin latency is part of the core trait and implemented by VST3, VST2, and
  AU v2.
- VST 2.4 is a first-class host format.
- ARA hosting is included in `notwig-rack-ara`.
- Native editor hosting is a separate, reusable crate rather than part of a
  specific host application.
- Linux X11 and Windows Win32 editor hosting plus PNG capture are supported.

## License

The host crates are MIT or Apache-2.0, at your option, matching upstream
truce-rack. The VST 2.4 ABI declarations and host implementation are original
to this fork and use the same dual license. They are fundamentally different
from the reference sources that informed them, but attribution to the original
VST2 authors is preserved in [`NOTICE`](NOTICE).

The vendored `third_party/ara2-bridge-host` fork is MIT OR Apache-2.0; ARA API
specification and generated ABI provenance remains Apache-2.0. See
[`NOTICE`](NOTICE) for details.

VST is a registered trademark of Steinberg Media Technologies GmbH. This
project is independent of Steinberg and is not endorsed by it.
