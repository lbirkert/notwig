# notwig-rack (umbrella)

Feature-gated umbrella crate for the [`notwig-rack`](../README.md) workspace.

CLAP, VST3, and VST 2.4 are enabled by default. LV2, Audio Unit v2, Audio Unit
v3, ARA, and the native editor host are opt-in. AU formats are Apple-only; LV2
needs the system `lilv-0` library.

| Feature | Default | Crate it enables | Platforms |
| --- | --- | --- | --- |
| `clap` | yes | `notwig-rack-clap` | all desktop platforms |
| `vst3` | yes | `notwig-rack-vst3` | all desktop platforms |
| `vst2` | yes | `notwig-rack-vst2` | all desktop platforms |
| `lv2` | no | `notwig-rack-lv2` | all desktop platforms with `lilv` |
| `au` | no | `notwig-rack-au` | Apple |
| `au3` | no | `notwig-rack-au3` | Apple |
| `editor` | no | `notwig-rack-editor` | macOS, Linux X11, Windows |
| `ara` | no | `notwig-rack-ara` + format ARA hooks | all desktop platforms |

## Usage

```toml
[dependencies]
notwig-rack = { path = "." }
```

```rust
use notwig_rack::core::scanner::PluginScanner;
use notwig_rack::clap::ClapScanner;
use notwig_rack::vst2::Vst2Scanner;
use notwig_rack::vst3::Vst3Scanner;

let clap_plugins = ClapScanner::new().scan()?;
let vst3_plugins = Vst3Scanner::new().scan()?;
let vst2_plugins = Vst2Scanner::new().scan()?;
# Ok::<(), notwig_rack::core::Error>(())
```

To opt into LV2, Audio Unit formats, and native editor hosting:

```toml
[dependencies]
notwig-rack = { path = ".", features = ["lv2", "au", "au3", "editor"] }
```

The `editor` feature re-exports `notwig-rack-editor` as
`notwig_rack::editor_window`.

## License

MIT or Apache-2.0, at your option.
