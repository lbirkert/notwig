# Notwig monorepo

Notwig is in early development. I disclose that I am using artificial intelligence to write most of the code in this project. I acknowledge that while I try to review most of the code, I simply did not have the time yet to do so.

Notwig will stablelize over time, which at the current stage requires us to perform any breaking changes. Do not try to use Notwig as a replacement for any serious project yet. It is not. It may become one, but currently it is just a hobby project.

I don't intend to accept any Pull Requests. My idea is that I have full control and full responsibility over the core application while making it easy for users to extend the application if they choose so. I might merge good extensions into the app core over time if I choose so. Don't expect anything from me though.

----

This repository is a **multi-project monorepo**. It contains several
independent Cargo workspaces that are developed together but can be built,
tested, and released separately. There is no root Cargo workspace; open the
directory of the project you want to work on.

| Project | What it is | Workspace | Start here |
| --- | --- | --- | --- |
| [`notwig/`](notwig/) | Open-source, lightweight digital audio workstation | [`notwig/Cargo.toml`](notwig/Cargo.toml) | [`notwig/README.md`](notwig/README.md) |
| [`effekt/`](effekt/) | Audio-plugin host library for CLAP, VST3, VST2, LV2, AU, and ARA | [`effekt/Cargo.toml`](effekt/Cargo.toml) | [`effekt/README.md`](effekt/README.md) |
| [`teilbar/`](teilbar/) | Bare-metal extension host and UI composition framework | [`teilbar/Cargo.toml`](teilbar/Cargo.toml) | [`teilbar/docs/introduction.md`](teilbar/docs/introduction.md) |

## Projects

### Notwig

Notwig is an open-source, lightweight DAW for macOS, Linux, and Windows. It
focuses on a small set of carefully designed, extensible features instead of
feature parity with a commercial DAW. The workspace lives in [`notwig/`](notwig/)
and its mdBook documentation lives in [`notwig/docs/`](notwig/docs/).

- User guide, extension guide, and architecture: [`notwig/docs/00_introduction.md`](notwig/docs/00_introduction.md)
- Build, run, test, and packaging instructions: [`notwig/README.md`](notwig/README.md)
- Project conventions: [`notwig/AGENTS.md`](notwig/AGENTS.md)

### Effekt

Effekt is a Rust audio-plugin host with one trait surface for CLAP, VST3,
VST 2.4, LV2, Audio Unit v2/v3, and ARA. It is an independent workspace in
[`effekt/`](effekt/) and does not depend on Notwig. Notwig consumes Effekt for
native plugin hosting.

- Support matrix, quick start, and crate list: [`effekt/README.md`](effekt/README.md)
- Architecture: [`effekt/ARCHITECTURE.md`](effekt/ARCHITECTURE.md)
- mdBook sources: [`effekt/docs/`](effekt/docs/)

### Teilbar

Teilbar is a bare-metal modular application framework built around the idea that
everything is an extension. It owns the extension runtime and UI composition
model: extension points, typed async interfaces, `UiBuilder`, and the packaging
CLI. It is an independent workspace in [`teilbar/`](teilbar/) and does not
depend on Notwig.

- Overview and minimal host/extension examples: [`teilbar/docs/introduction.md`](teilbar/docs/introduction.md)
- Technical reference: [`teilbar/docs/technical/core_concepts.md`](teilbar/docs/technical/core_concepts.md)

## Repository layout

```text
.
├── notwig/       Notwig DAW workspace, documentation, brand, packaging, scripts
├── effekt/       Effekt plugin-host workspace
├── teilbar/      Teilbar extension/UI framework workspace
├── .github/      Repository-level CI workflows for the Notwig site and artifacts
├── .gitignore    Repository-wide ignore rules
├── AGENTS.md     Monorepo-wide agent guidance
└── README.md     This file
```

## Working in a project

Each project owns its own `Cargo.toml`, `Cargo.lock`, README, license, and
build/test commands. Change into the project directory before running Cargo or
its scripts:

```sh
cd notwig
cargo run -p notwig-app
```

Run the checks for the project you changed, for example
`cargo test --workspace` from `notwig/`, `effekt/`, or `teilbar/`. Do not add a
crate to the repository root; add it to the owning project's workspace.

The `notwig/plan/` directory contains scratch planning notes and is not part of
the stable documentation. Notwig's mdBook builds from `notwig/book.toml`; run
`mdbook build notwig` from the repository root or `mdbook build` inside
`notwig/`.

## CI

The workflows under `.github/workflows/` operate on the project directories above.
`build-docs.yml` builds all three mdBooks with Mermaid diagrams rendered to SVG,
and `pages.yml` publishes them to `notwig.lbirkert.com/notwig/`,
`notwig.lbirkert.com/teilbar/`, and `notwig.lbirkert.com/effekt/`. The web app and
extension build workflows are temporarily disabled and are not part of the
deploy.

Desktop CI runs through `.github/workflows/desktop-e2e.yml` on the self-hosted
Linux and Windows desktop runners. `linux-notwig-e2e` and `windows-notwig-e2e`
run the Notwig workspace tests, while `linux-effekt-plugin-parity` and
`windows-effekt-plugin-parity` run the Effekt installed-plugin format parity
suite (Linux via `effekt/scripts/test-plugin-parity.sh`). Effekt and Teilbar
are built and tested from their own workspace roots.

## License

Each project carries its own license:

- **Notwig:** Mozilla Public License 2.0 — [`notwig/LICENSE`](notwig/LICENSE)
- **Effekt:** MIT OR Apache-2.0 — [`effekt/LICENSE-MIT`](effekt/LICENSE-MIT),
  [`effekt/LICENSE-APACHE`](effekt/LICENSE-APACHE)
- **Teilbar:** MIT OR Apache-2.0 — [`teilbar/LICENSE-MIT`](teilbar/LICENSE-MIT),
  [`teilbar/LICENSE-APACHE`](teilbar/LICENSE-APACHE)
