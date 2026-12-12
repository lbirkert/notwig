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
  `teilbar` + `teilbar-ui` (`UiBuilder`) for extension-authored UI, CPAL, and
  `effekt` for VST3/VST2/CLAP/LV2/AU hosting.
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

1. **UiBuilder only.** All chrome and pane drawing must use `UiBuilder`
   primitives. Never draw with egui primitives and never use `guest_egui`.
   `UiBuilder` already carries the input snapshot, style and clip rectangle;
   do not pass an `egui::Context` around to retrieve them. Every measured
   experiment must be UiBuilder-only.
2. **Start with egui builtins.** Clickable, hover, pressed, selected and focus
   behaviour of every widget must match egui. Add comparison tests that drive
   identical pointer input through egui's widget and the `UiBuilder` equivalent
   and assert the same result and appearance (`crates/notwig-app/tests/ui_pixels.rs`).
3. **Analyse rects and layout, not just colours.** For each pane determine its
   exact rect, padding, spacing, borders and text geometry. Use the headless
   vertex/triangle dumps and per-panel diagnostics to find differences.
4. **Keep reusable components in `notwig-ui`.** Generic egui-equivalent widgets
   belong in `teilbar-ui`. Panes must use those shared primitives rather than
   reimplementing layout or interaction math.
5. **Use Teilbar APIs directly.** Import from `teilbar` / `teilbar-ui` /
   `teilbar-ext` directly; do not rely on re-exported `UiBuilder` aliases.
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
9. **Use `ui_scope!` for every child builder.** Whenever code constructs a child
   builder (`ui.row`, `ui.column`, `ui.stack`, `ui.child`, `ui.child_at`, and
   similar), then fills it and adds it, wrap it in `ui_scope!` so the child
   borrow and the add cannot drift apart. The only exception is when a builder
   is passed directly to an extension point. Do not leave a `let mut child =
   ui.column(...)` followed by separate drawing and `ui.add(child)` calls.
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
   - Missing-glyph spam comes from replacing epaint's fallback fonts in the
     `UiBuilder` measurement context. Merge host fonts as trailing fallbacks;
     never clear `FontDefinitions::families` outright.

## 2. Extension architecture: non-negotiable rules

This is the composition model. Do not reintroduce the old indirection.

1. **STRICT: never access another extension through its implementation type.**
   Extension code must only reach other extensions via their traits and points
   (`cx.extension(StatusBarEp)`, `cx.extensions(...)`, or a direct trait call on
   a handle). Passing `Arc<dyn ...Region>` implementations around, constructing
   another extension's struct, or calling a concrete implementation's `draw` is
   forbidden — even from the root extension. Layout helpers call points, not
   implementation objects.
2. **One singleton root extension.** `CoreApp` implements `App` and is the
   only implementation of `AppEp`. It composes the whole application by calling
   every other extension point recursively. The host calls only
   `cx.extension(AppEp).draw(builder)`; `notwig-shell` is a facade of re-exports
   and contains no extension calls or layout logic.
3. **Extensions are implemented sanely.** Keep `CoreArranger`, `CoreSidebar`,
   `CoreAppBar` and every other `Core*` implementation in `notwig-ext-core`.
   Their `draw` methods own the drawing: they call the pane's drawing code
   directly. `notwig-ext-core` owns that drawing code as well, so the
   dependency direction stays one-way. Do not look up a callback object in
   shared state and delegate to it.
3. **No side-channel state.** `PaneDrawers`, `region_drawer!`, and every
   "fetch a drawer and call it" shim are removed. Host state is read only where
   the drawing contract genuinely needs it. Fetch the slices you need through
   `AppDocumentEp`, `AppDeviceRegistryEp`, `AppUiStateEp`, `AppWaveformsEp`,
   and the runtime slice points (`AppTransportEp`, `AppMetersEp`,
   `AppAudioFilesEp`, `AppAudioSettingsEp`, `AppEngineEp`, `AppDspEp`,
   `AppProjectEp`, `AppRecordingTakesEp`, `AppClipboardEp`, `AppExtensionsEp`,
   `AppExtensionIconsEp`, `AppExtensionIndexEp`), and save only the slices you
   changed. Drawing helpers take explicit narrow slice parameters (`&mut
   AppUiState`, `&ProjectDoc`, `&TransportView`, `&MetersView`, `&EngineView`,
   `&DeviceRegistry`, `&WaveformCache`); do not introduce an aggregate app-state
   parameter. Local view state (scroll offsets, hover/drag scratch, panel
   sizes) is owned by the extension that draws it, not round-tripped through
   shared UI state. Never use `ctx.state`, thread-locals, raw-pointer scoped
   state, `HostUiContext`, or another state registry.
4. **No macros.** Do not add macros to Notwig. This includes draw-state
   helpers, extension-call wrappers, layout shorthands, and replacements for
   removed macros. Call extensions and state points directly and write the
   explicit code at each site, even when it repeats. Macros obscure ownership
   and state flow and will hinder the migration to a proper state-management
   system. Existing UI-definition macros such as `ui_scope!` are the only
   exception. Delete `pane_point!` in `views/shell/region.rs` and
   `region_drawer!` in `pane_drawers.rs`; do not replace either one.
5. **Ask, don't guess.** When requirements are ambiguous, ask at most five
   focused questions in one batch. Do not assume scope, layout or state-flow
   decisions when the answer changes the implementation.
6. **Preludes for Teilbar and Notwig.** `teilbar::prelude` includes
   `teilbar_ext::prelude::*` and `teilbar_ui::prelude::*` (when the umbrella
   crate's `ui` feature is enabled), re-exporting macros, `ExtensionContext`,
   `ExtensionError` and `UiBuilder`. `notwig_ext_core::prelude` builds on it.
   Every extension module starts with `use teilbar::prelude::*;` instead of
   flat import lists.
7. **The context type is `ExtensionContext`.** The former `Cx` was renamed
   across Teilbar and Notwig; the proc macro recognises `ExtensionContext` as
   the task context. The older registry view is called `RegistryContext`. Do
   not reintroduce `Cx`.
8. **`::core::future::ready(()).await;` is a no-op await.** It exists only to
   satisfy the `#[teilbar_ext_trait]` rewriting of `async fn` into
   `fn -> impl Future`; it yields an already-completed future and does no work.
   Do not treat it as a yield point, a scheduling hint, or a bug. Remove it only
   when the macro no longer needs an await in the body.
9. **Extension points are identified by pack + interface name.** Never write
   an explicit `id = "..."` on `#[teilbar_ext_point]`; the macro derives the id
   from the pack id and point name. Keep core registrations under the fixed
   pack id `notwig.core`.
10. **Manifest/module order:** extension traits first, extension points second,
   optional `load` third. An extension crate's `lib.rs` is wiring only; put
   `load`/`unload`/`reload` last.

### 2.1 How to structure a UI extension precisely

- One file per extension: the trait, the point and the `Core*` implementation
  live together, in this order. The `draw` method is where the UI is built.
- **The reader of `draw` must see the UI add-on directly.** Do not hide it
  behind a trait object, a "drawer" registry, or a region abstraction. The only
  indirection allowed is a *reusable* helper (e.g. waveform painting, a
  reusable button) shared by several extensions.
- Compose child extensions only through their points:
  `cx.extension(ChildEp).draw(child)`. Never construct, store or call another
  extension's concrete implementation or `Arc<dyn ...>` object.
- Use `ui_scope!(ui.row(...), { ... })` and `ui_scope!(ui.column(...), { ... })`
  for nested UI definitions. Do not hand-roll `let mut child = ui.row(...);
  ...; ui.add(child)` chains.
- It is fine to split a large `draw` into private helper methods on the same
  extension struct in a separate `impl CoreX { ... }` block. Helpers must stay
  on the extension instance and only build UI for that extension.
- No `guest_egui`, no `PanelInput`/`PanelFrame`/panel-action helpers, and no
  egui primitives. Panels are not a concept: `UiBuilder` is the drawing API and
  already provides input, style, fonts and painting. Extensions draw into it
  directly.
- Do not add shared state merely to pass data to a sub-extension. State is used
  only when the drawing contract genuinely needs host-owned data that cannot
  be passed as an argument; fetch only the relevant state slice through its
  `App*Ep` and pass it explicitly, never through a helper or side channel.
- Async trait methods may contain plain synchronous code. Never add fake
  awaits such as `::core::future::ready(()).await`.
- **STRICT: no `block_on` anywhere in extension code.** Always call other
  extensions with `.await` inside async methods. `block_on` deadlocks external
/WASM extensions; it is only for the host runtime outside extension methods.
- Start extension files with `use teilbar::prelude::*;`. The context type is
  `ExtensionContext` and the macros (`teilbar_ext_trait`, `teilbar_ext_point`)
  are imported from the prelude.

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
