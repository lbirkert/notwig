# AGENTS.md

This is a multi-project monorepo. Each top-level project is an independent
Cargo workspace with its own README, build/test commands, and conventions.
There is no root Cargo workspace.

## Projects

- [`notwig/`](notwig/) — the Notwig DAW. Read [`notwig/AGENTS.md`](notwig/AGENTS.md)
  before changing code, and [`notwig/README.md`](notwig/README.md) for build and
  test commands. Stable documentation is the mdBook under [`notwig/docs/`](notwig/docs/).
- [`effekt/`](effekt/) — the audio-plugin host library. Read
  [`effekt/README.md`](effekt/README.md),
  [`effekt/ARCHITECTURE.md`](effekt/ARCHITECTURE.md), and the mdBook under
  [`effekt/docs/`](effekt/docs/).
- [`teilbar/`](teilbar/) — the extension host and UI composition framework. Read
  the mdBook under [`teilbar/docs/`](teilbar/docs/) and the crate READMEs.

## Repository rules

- Work from the project directory you are changing. Do not create dependencies,
  generated files, or a Cargo manifest at the repository root.
- Keep cross-project dependencies explicit and one-directional. Notwig may
  depend on Effekt; Effekt and Teilbar must not depend on Notwig.
- Update the owning project's README, docs, and tests in the same change that
  alters its behavior or public API.
- Follow the owning project's AGENTS.md and architecture documents. When a
  project has no AGENTS.md, use its README and architecture page.
- Run the owning project's checks before finishing. For Notwig that is
  `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  and `cargo test --workspace` from `notwig/`.
- Root `.github/workflows/` contains repository-level CI. Update it when a
  project moves or its build layout changes.
