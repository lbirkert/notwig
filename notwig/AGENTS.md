# AGENTS.md

These instructions apply to the `notwig/` workspace in the
[Notwig monorepo](../README.md). The repository-root [`AGENTS.md`](../AGENTS.md)
defines monorepo-wide rules. This file is the authority for Notwig code, UI
parity work, and the extension architecture.

## Project gist

Notwig is an open-source, feature-light DAW built around a small number of
carefully designed, extensible features. It is in the implementation phase.

- **Priorities:** extensibility, simplicity, few high-quality features, stable
  and correct real-time DSP.
- **Stack:** Rust, Cargo workspace, `egui`/`wgpu` for the host renderer,
  `teilbar` (direct synchronous in-process extensions), `notwig-ui` for
  shared direct-egui widgets and panel contracts, CPAL, and `effekt` for
  VST3/VST2/CLAP/LV2/AU hosting. Teilbar has no WASM/native dynamic loading or
  async RPC boundary; see `../teilbar/docs/in-process.md`.
- **Platform:** macOS first; Linux and Windows 11 are supported for the native
  app and plugins. Platform-specific code sits behind adapters.
- **State flow:** canonical state lives in `ProjectDoc`. Views read
  `RuntimeView`/`ProjectDoc` and emit `UiIntent`; they never mutate the document
  directly. Behaviour belongs in `Workspace` or the app layer.
- **Dependency direction:** `notwig-core` must stay free of I/O, UI, plugin
  loading, and real-time execution. Notwig may depend on Effekt; Effekt and
  Teilbar must not depend on Notwig.
- Read [`docs/03_development/00_architecture.md`](docs/03_development/00_architecture.md)
  and the relevant crate `README.md` before changing code.

## 1. UI parity: non-negotiable rules

The goal is **exact** visual and functional parity with the pre-rewrite egui
application. Work pane by pane until every measured diff is zero.

1. **egui directly.** All UI is drawn directly with `egui`. The `UiBuilder`
   scene/layout engine was removed. Architecture and behavior for the shell
   live in `notwig-ui` and must remain identical to the pre-UiBuilder
   implementation in `notwig-old` / git history `f768aea5`.
2. **Start with egui builtins.** Clickable, hover, pressed, selected and focus
   behavior of every widget must match egui's builtins.
3. **Analyse rects and layout, not just colors.** For each pane determine its
   exact rect, padding, spacing, borders and text geometry.
4. **Keep reusable components in `notwig-ui`.** Generic direct-egui widgets and
   drawing helpers belong in `notwig-ui`. Panes must use those shared
   primitives rather than reimplementing layout or interaction math.
5. **Use Teilbar APIs directly.** Import extension APIs from `teilbar-ext` and
   direct-egui helpers from `notwig-ui`.
6. **Comboboxes must stay comboboxes.** Where the original application used a
   `ComboBox`, the port must use `combo_box` / `combo_box_sized` — never a row
   of buttons, a cycling button, or a hand-rolled popup. This applies to every
   selector (time signature, track input, monitor mode, analyzer resolution and
   speed, snap level, EQ band and type, render format and bit depth, audio
   channel format and master output, and any future selector). Give each a
   persistent open/selection state (`AppUiState::combo_states`) and emit the
   same intents on selection. Popups must show hover feedback and option rows
   that match egui.
7. **Measure before keeping a change.** The evidence loop is:
   `report_per_panel_pixel_differences`, `report_topbar_control_differences`,
   the triangle dump, `ui_pixels`, and PPM/PNG comparisons. Keep only changes
   that are net improvements. Record a measured regression and revert it
   instead of stacking hacks.
8. **Strict full-frame parity tests stay `#[ignore]` until every per-panel
   count is zero.** Do not unignore them early and do not claim parity while
   any count is non-zero.
9. **No new builder macros.** `ui_scope!` is retired with the builder engine;
   do not add replacement UI macros.
10. **Known traps to avoid repeating:**
   - The top bar's row flows taller than its visual rect; the shell rewinds the
     cursor so the gap and body land on baseline rows. Do not "fix" this with
     fixed sizes or spacer sweeps.
   - The sidebar/arranger/status/app-bar borders are 1px `(60, 60, 60)` strokes
     at their exact pane edges; missing borders become black gaps.
   - Colour swatches wrap (`horizontal_wrapped`); a single row shifts the
     arranger.
   - Popups/windows need their close button (`window_with_close`), including
     render, DSP, notifications and help.
   - macOS reserves a 78px leading strip so the app-bar project card and brand
     do not collide with native window buttons.
   - Keep epaint's default fonts as trailing fallbacks; never clear
     `FontDefinitions::families` outright.

## 2. Extension architecture: non-negotiable rules

This is the composition model. Do not reintroduce the old indirection.

1. **STRICT: never access another extension through its implementation type.**
   Extension code must only reach other extensions via their traits and points
   (`cx.extension(StatusBarKey)`, `cx.extensions(...)`, or a direct trait call
   on a borrowed reference). Passing `Arc<dyn ...Region>` implementations around, constructing
   another extension's struct, or calling a concrete implementation's `draw` is
   forbidden — even from the root extension. Layout helpers call points, not
   implementation objects.
2. **The shell is a direct-egui UI.** `notwig-ui::NotwigUi` owns the
   legacy shell, editors, windows, and overlays and is driven directly by the
   app host with an `egui::Context`. Extension panels, audio sub-editors, and
   bottom panels are still resolved through extension points and drawn into
   their reserved areas; `notwig-ext-core` keeps their contracts and state
   slices.
3. **No side-channel state.** The host owns a shared `StateStore`; each state
   responsibility is a separate object declared with `pack.defines_state::<T>()`
   and read through `cx.state::<T>()`. Never use `ctx.state`, thread-locals,
   raw-pointer scoped state, `HostUiContext`, or another state registry.
4. **No macros.** Do not add macros to Notwig. Call extensions and state points
   directly and write explicit code at each site, even when it repeats.
5. **Ask, don't guess.** When requirements are ambiguous, ask at most five
   focused questions in one batch. Do not assume scope, layout or state-flow
   decisions when the answer changes the implementation.
6. **Keep contracts in `notwig-ext-core` and reusable drawing in `notwig-ui`.**
   `notwig-ui` now exposes only direct-egui helpers, panel contracts, the
   waveform renderer, and controls.
7. **The context type is `ExtensionContext`.** The former `Cx` was renamed
   across Teilbar and Notwig; the proc macro recognises `ExtensionContext` as
   the call context. Do not reintroduce `Cx`.
8. **Extensions are synchronous and in-process.** Trait methods are plain
   `fn`s, `cx.extension(Point)` returns a borrowed reference guard that
   dereferences to the trait implementation, and mutable references and
   `egui::Ui` can be passed directly. Registration uses `Arc` factories:
   `pack.adds(Point, || std::sync::Arc::new(CoreImpl))`. Do not add `async fn`,
   `.await`, `block_on`, serialization payloads, or transport/task plumbing to
   extension boundaries. Cross-process/WASM extensions are out of scope because
   they cannot support the same direct-reference API; see
   `../teilbar/docs/in-process.md` for the trade-off.
9. **Every extension trait is accompanied by an extension key.** Traits are
   plain Rust traits (no `#[teilbar_ext_trait]`). Singletons use unit keys
   `#[teilbar_ext_key(Trait)] pub struct TraitKey;`, open-ended families use
   tuple keys `#[teilbar_ext_key(Trait)] pub struct TraitKey<'a>(&'a str);`.
   Fixed points (`#[teilbar_ext_point]`) remain only for legacy contracts.
10. **Manifest/module order:** extension traits first, extension keys second,
   optional `load` third. An extension crate's `lib.rs` is wiring only; put
   `load`/`unload`/`reload` last.

### 2.1 How to structure a UI extension precisely

- One file per extension: the trait, the key and the `Core*` implementation
  live together, in this order. The `draw` method is where the UI is built.
- **The reader of `draw` must see the UI add-on directly.** Do not hide it
  behind a trait object, a "drawer" registry, or a region abstraction. The only
  indirection allowed is a *reusable* helper (e.g. waveform painting, a
  reusable button) shared by several extensions.
- Extension panels are drawn directly with egui and return `PanelFrame` data
  through their contracts. Never construct, store or call another extension's
  concrete implementation or `Arc<dyn ...>` object.
- It is fine to split a large `draw` into private helper methods on the same
  extension struct in a separate `impl CoreX { ... }` block.
- Draw with egui directly. `UiBuilder` and its scene/layout engine no longer
  exist.
- Do not add shared state merely to pass data to a sub-extension. State is used
  only when the drawing contract genuinely needs host-owned data that cannot
  be passed as an argument; fetch only the relevant state object through
  `cx.state::<T>()` and pass it explicitly, never through a helper or side
  channel.
- Trait methods are synchronous plain `fn`s. Call other extensions through
  their extension points directly (passing `cx` explicitly when the trait
  method takes it); do not wrap calls in async/await, tasks, channels or
  `block_on`.
- The context type is `ExtensionContext`; import extension traits and points
  directly.

## 3. UI correctness checklist (regressions already seen)

- No black gaps between panes: top bar → body → status, sidebar → arranger,
  and below the footer. Verify with exact pixel dumps, not by eye.
- Pane borders are present at their exact 1px rows/columns.
- Colour swatches use the baseline 30-colour palette plus the "inherit"
  swatch, and wrap instead of overflowing into one row.
- Every window that the original closed with an X uses `window_with_close`.
- On macOS the project card and brand are shifted right of the native window
  buttons.
- No missing-glyph warnings in the console (`RUST_LOG=warn`), and text metrics
  remain identical to the host's fonts.
- When changing a selector, check that it is still a combobox and that its
  popup, hover and selection behaviour match egui.

## 4. Code style and ownership

- One primary responsibility per file; split at subsystem seams, not arbitrary
  line counts. Tests live in `crates/*/tests/`, sources in `src/`.
- Default to narrow visibility: private helpers, `pub(crate)` for crate-internal
  sharing, `pub` only for a designed, documented, stable API.
- Extract shared behaviour when duplication is real; prefer a small deep
  interface over a heavily parameterized helper.
- Prefer pure functions and explicit state transitions. IDs are caller-supplied;
  domain code does not allocate IDs or use randomness. Use ordered collections
  when iteration order affects behaviour, persistence or tests.
- Return typed errors at boundaries; panic only on internal invariant
  violations. The audio callback must not allocate, block, do I/O, load
  plugins, compile DSP, or run unbounded work. Never hold locks during heavy
  work.
- Use the shared editing algebra for arranger and editor operations; do not add
  a second copy of copy/cut/paste/duplicate/trim logic.
- Comments explain non-obvious reasons and invariants, not the code itself.

## 5. Tests and verification

Run the standard checks from `notwig/` after code changes:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For UI parity specifically, also run:

```sh
cargo test -p notwig-app --test ui_pixels
cargo test -p notwig-app --test ui_baseline_parity report_per_panel_pixel_differences -- --nocapture
cargo test -p notwig-app --test ui_baseline_parity report_topbar_control_differences -- --nocapture
cargo test -p notwig-app --test ui_baseline_parity capture_current_triangles -- --nocapture
```

`notwig_ui::test_api` is test-only. Add headless `egui::Context`/`RawInput`
tests when adding a panel, window, widget or interaction. For docs-only changes
verify links and run `mdbook build`.

## 6. Working style

- Move quickly and be efficient. Prefer a clear architectural fix over a long
  series of pixel micro-tweaks; measure, keep net improvements, and revert
  regressions immediately.
- Do not repeat experiments that were already measured and reverted. Consult
  git history and the diagnostics before trying a similar change.
- Show evidence before claiming success: command output, test results, or the
  relevant file contents. Never claim full parity until the strict tests pass
  unignored and every per-panel count is zero.
- Keep user-owned work out of commits. Files such as this one, documentation
  pages, core dumps and other pre-existing local modifications are not part of
  a parity change unless the user explicitly includes them.
- Commit only when the user asks. Inspect `git status`, `git diff` and recent
  history first; stage only intended files and write a concise message.

## 7. Documentation

Documentation is part of the change, not a follow-up. Update crate READMEs and
`docs/03_development` pages in the same patch that changes user-visible
behaviour, an extension API, a crate boundary, a persisted format, or an
architectural invariant. Keep the audience sections `01_users`, `02_extensions`
and `03_development` intact, use `<number>_` prefixes, and register pages in
`docs/SUMMARY.md`.
