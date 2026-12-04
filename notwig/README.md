# notwig

[![OctoCounts](https://api.octocounts.com/badge/lbirkert/notwig/branch/main)](https://octocounts.com/github/lbirkert/notwig/tree/main)

> This directory is an independent Cargo workspace inside the
> [Notwig monorepo](../README.md). Run the commands in this guide from
> `notwig/`.

Notwig is an open-source, lightweight digital audio workstation for macOS,
Linux, and Windows. It focuses on a deliberately small set of well-designed,
extensible features instead of feature parity with a large commercial DAW.

Bitwig Studio is the main reference for interaction and workflow ideas. Notwig
is not a Bitwig clone, a drop-in replacement, or an attempt to reproduce its
feature set. It is an independent project with its own smaller scope.

## Disclaimer

This project is not designed to be a replacement for Bitwig Studio. I love
Bitwig, which is exactly why I use it as a reference for interaction and
workflow ideas while building my own implementation. I want an open-source,
lightweight DAW that is easy to understand, pleasant to use, and can be
extended without carrying the weight of a full commercial feature set.

Notwig is not affiliated with or endorsed by Bitwig GmbH. No Bitwig code,
assets, or other copyrighted material is used in this project.

## What Notwig is

- An Arranger-first DAW with a linear timeline and non-destructive clip editing.
- A small, focused tool: fewer features, but each one designed and tested with care.
- An extensible codebase built as a Rust workspace with clear crate boundaries.
- A real-time audio engine that prioritizes correctness and predictable behavior.
- A desktop application with platform-specific code kept behind adapters.

## Scope

Notwig is an early-stage desktop application with arranging, editing, mixing,
linear audio recording, and offline rendering. Current features, candidate next
milestones, and deferred scope live in the
[roadmap](docs/03_development/06_roadmap.md) and
[platform support](docs/03_development/27_platform_support.md) pages.

## Build and run

Requirements: a recent Rust toolchain and the platform audio/plugin SDKs needed
by `cpal` and the sibling Effekt workspace. Linux needs ALSA and X11
development packages; Windows uses the MSVC toolchain with Visual Studio Build
Tools. See [Platform Support](docs/03_development/27_platform_support.md).

Native plugin formats are Cargo features on `notwig-app`:

| Feature | Formats |
| --- | --- |
| `au` | AU v2 and AU v3 (macOS only) |
| `clap` | CLAP |
| `vst` | VST3 and VST2 |
| `lv2` | LV2 (opt-in; needs system `lilv`, e.g. `brew install lilv` or `liblilv-dev`) |

The default native build enables AU, CLAP, and VST. Enable LV2 explicitly:

```sh
cargo run -p notwig-app --features lv2
```

To build or test without any native plugin format:

```sh
cargo test -p notwig-app --no-default-features --features native
```

```sh
cargo run -p notwig-app
cargo run -p notwig-app -- ui path/to/project.notwig
```

Cross-platform plugin parity tests run through Cargo:

```sh
cargo test -p notwig-engine --test plugin_format_parity -- --no-audio --no-gui
```

Packaging assets live under `package/`. Build a Linux AppImage with
`scripts/build-appimage.sh`, a macOS app bundle with
`scripts/build-macos-app.sh`, or a Windows installer with
`scripts/build-windows-installer.ps1`. Full platform details, including Linux
X11 editor support and Windows setup, are in
[Platform Support](docs/03_development/27_platform_support.md).

Browser build:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
wasm-pack build crates/notwig-app --target web --release \
  --out-dir ../../target/web/pkg --out-name notwig_web \
  -- --no-default-features --features web
mkdir -p target/web
cp package/web/index.html package/web/styles.css target/web/
python3 -m http.server --directory target/web 8080
```

The browser build stores projects in a `Projects` folder inside the Origin
Private File System (OPFS) and uses WebAudio through CPAL. Project open and save
use an in-app project picker, and **FILE > Download Project** exports the
project folder as a `.notwig.zip`. Local audio and extension ZIP files are read
through the browser's standard file input. Native VST3/VST2/CLAP/LV2/AU plugins
are unavailable. Browser extensions run through the browser WebAssembly host:
only `wasm` entrypoints are eligible, the stock extension is fetched from the
same origin, and ZIP packages can be installed into browser storage. Audio starts
after the first user gesture.

CI publishes the docs at `https://notwig.lbirkert.com/` and the app at
`https://notwig.lbirkert.com/app/`.

CLI commands:

```sh
cargo run -p notwig-app -- new path/to/project.notwig
cargo run -p notwig-app -- demo
cargo run -p notwig-app -- render path/to/project.notwig out.wav [--start BEATS] [--end BEATS]
cargo run -p notwig-app -- info path/to/project.notwig
cargo run -p notwig-app -- loopback
```

Checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Without native plugin formats or their system libraries:
cargo test -p notwig-app --no-default-features --features native
```

## Documentation

The documentation is an mdBook under `docs/`, organized by audience:

- [`docs/00_introduction.md`](docs/00_introduction.md) — what Notwig is and how
  to choose a reading path.
- [`docs/01_users/`](docs/01_users/) — user guide: workspace, projects,
  arranging, audio and MIDI editing, devices, rendering, and settings.
- [`docs/02_extensions/`](docs/02_extensions/) — extension quickstart, package
  format, device API, panel API, and distribution.
- [`docs/03_development/`](docs/03_development/) — the core system references:
  architecture, extension system, audio processing, plugins, logging,
  engine process supervision, platform support, and roadmap. Older internal
  design pages live under [`docs/archive/03_development/`](docs/archive/03_development/)
  and are intentionally outside the book.

Each crate has its own `README.md` describing its exact responsibility and
boundaries. Install `mdbook` and the `mdbook-mermaid-ssr` preprocessor
(`cargo install mdbook mdbook-mermaid-ssr`), ensure Chromium or Chrome is
available, then run `mdbook build` from this directory (`notwig/`). Set
`CHROME=./scripts/chrome-no-sandbox` when the build environment cannot use the
Chrome sandbox (containers and CI). The preprocessor renders Mermaid diagrams
to SVG during the build. `docs/theme/mermaid.css` gives those inline SVGs a
light background so they stay readable in dark mdBook themes. Flowchart HTML
labels are disabled in `book.toml` so node sizes follow SVG text metrics instead
of a build-machine HTML layout that can clip in other browsers. CI builds all
three project books with the same preprocessor and publishes this one under
`https://notwig.lbirkert.com/notwig/`.

## Inspiration

- [truce-audio/truce-rack](https://github.com/truce-audio/truce-rack) — CLAP/VST3/LV2/AU plugin loading.
- [hikarucorporation/hikaru-openlive](https://github.com/hikarucorporation/hikaru-openlive) — Bitwig-inspired UI/workflow ideas.

## License

Notwig is licensed under the [Mozilla Public License](LICENSE).
