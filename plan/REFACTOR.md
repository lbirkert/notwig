# Full UI extension / UiBuilder migration

Goal: the application draws through one entrypoint, `AppExtension::draw`, and
every application region is an individual extension implementation built on
`UiBuilder`. No application view depends on `egui::Ui`. `notwig-ui` owns the
builder, layout, input, and all extension-neutral widgets.

This plan is executed top to bottom. Each stage must leave the workspace green
(`cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`). The legacy full-screen guest leaf stays as the
fallback until the last stage, but every migrated region is removed from it as
soon as its builder implementation lands.

## Progress

- [x] Stage 1 — Interaction core
- [x] Stage 2 — Drawing primitives
- [x] Stage 3 — Widget library
- [x] Stage 4 — Region framework and host context
- [x] Stage 5 — Shell
- [~] Stage 6 — Sidebar / info (builder sidebar composes track, device, clip, and time selections with editing controls and chain navigation; file info and color editors remaining)
- [~] Stage 7 — Arranger (grid, bar ruler, track add/mute/solo, clips, selection, playhead, loop range, and clip drag/drop composed; clip resize handles, double-click clip creation, time selection, context menus, automation lanes, and drop targets remaining)
- [~] Stage 8 — Audio editor (composed with waveform, slice selection, move/trim drag, gain-curve view, sub-editor selector, and range selection; gain editing, fades, extension sub-editors, and actions parity remaining)
- [~] Stage 9 — MIDI editor (composed with note rendering, selection, preview audition, move/resize drag, velocity lane, double-click creation, double-click deletion, and marquee selection; keyboard and clipboard parity remaining)
- [~] Stage 10 — Device editor (composed with chain list, parameter cards, browser window, EQ response, and a guest device-panel leaf; stock bodies and full parity remaining)
- [~] Stage 11 — Bottom panels and extension surfaces (core editor panels, package extension bottom panels, device panels, and audio sub-editors are builder-hosted; guest-frame painting and full panel parity remaining)
- [~] Stage 12 — Windows and remaining views (builder windows for notifications, help, DSP, render, project picker, settings with category navigation, audio settings, shortcuts list, extension list, and the device browser; full settings pages and recovery contents remaining)
- [~] Stage 13 — Remove the legacy path (builder body leaf, legacy app fallback leaf, and body/status-only entrypoints removed; the legacy test-only full-screen path and unported window internals remain)

## Invariants

- One draw entrypoint: the app invokes only `AppExtension::draw` (via
  `notwig-app::UiHost`). Regions are reached recursively through typed handles.
- `UiBuilder` owns frame input (`UiInput`) and frame actions (`UiAction`).
  `child()` clones the input; `add()` propagates child actions.
- Widgets are immediate mode: `if ui.button("Play").pressed() { ... }`.
- No `egui::Ui` in `notwig-ui`. `egui` remains only for geometry, text metrics,
  and host painting.
- Interaction state that must survive a frame lives in host-owned memory and is
  injected through `UiInput` (active id, focus, scroll offsets, keyboard text).
- Complex custom painting may use a `guest_egui` leaf, but only for leaf paint
  regions; it must not become a whole-region fallback.

## Stages

### Stage 1 — Interaction core

- Extend `UiInput`: focus id, keyboard text/keys, hover, pointer capture,
  scroll, modifiers, time, and pointer button state.
- Extend `Response`: hovered, pressed/clicked, released, dragged, drag
  started/stopped, drag delta, rect, focus, cursor request.
- Add `UiBuilder` interaction helpers: `interact`, `hovered`, `allocate_rect`,
  `set_cursor_icon`, `request_focus`, `focused`, `push_action`.
- Add host memory plumbing so active/focus/scroll survive frames.
- Tests: button press/release, drag capture, focus, child input cloning, action
  propagation.
- Exit: all interaction tests pass; `egui::Ui` absent from `notwig-ui`.

### Stage 2 — Drawing primitives

- Extend `UiKind`/`PlacedKind` with renderer-neutral shapes: filled/stroked
  rects, lines, circles/arcs, polylines, meshes, images/textures, and text.
- Teach `notwig-app::ui_renderer::Renderer` to paint every primitive.
- Add `UiBuilder` helpers for each primitive.
- Tests: scene layout + headless paint for every primitive.
- Exit: widgets can be drawn without `egui::Painter`.

### Stage 3 — Widget library

- Move extension-neutral widgets back into `notwig-ui` and rewrite them on
  `UiBuilder`: label, button, checkbox/toggle, slider, drag value, text edit,
  dropdown/combo, scrollbar, tooltip, menu/popup, window/overlay, image/icon.
- Re-export the builder widget API from `notwig-ext-api` for extensions.
- Update `notwig-ext-devices` and `cargo-notwig-ext` templates to the builder
  widget API.
- Tests: headless interaction tests for every widget.
- Exit: no application widget needs `egui::Ui`.

### Stage 4 — Region framework and host context

- Add region contracts and points: shell/toolbar, sidebar, arranger,
  audio-editor panel, bottom panel, device editor, MIDI editor, settings,
  overlays.
- Add bounded region contexts (view data snapshots) and a `UiHostContext`
  carrying host memory and action routing.
- Map `UiAction` to `UiIntent`/commands in the app.
- Register core region implementations; `AppExtension` composes them.
- Tests: composition, action routing, context round-trips.
- Exit: `AppExtension` composes region extensions with no legacy leaf.

### Stage 5 — Shell

- Port app bar, transport/top bar, status bar, command palette, help/overlays,
  drag/drop previews, and shortcut routing into the shell extension.
- Delete the shell portion of `NotwigUi::show`.
- Tests: headless shell render, shortcuts, drag/drop.
- Exit: shell runs entirely on `UiBuilder`.

### Stage 6 — Sidebar / info

- Port the info panel (track, device, clip, file, time) and its widgets.
- Delete the info-panel portion of the legacy view.
- Tests: info layout and interactions.
- Exit: sidebar runs entirely on `UiBuilder`.

### Stage 7 — Arranger

- Port the arranger: timeline grid, track headers/lanes, clips, selection,
  drag/drop, automation lanes, playhead, loop range.
- Use builder primitives and the timeline widget library; no `egui::Ui`.
- Delete the arranger portion of the legacy view.
- Tests: timeline math, clip interaction, selection, drop targets.
- Exit: arranger runs entirely on `UiBuilder`.

### Stage 8 — Audio editor

- Port the audio clip editor: clip model, waveform drawing, curve/line editor,
  slices, range selection, bottom panel, actions.
- Delete the audio-editor portion of the legacy view.
- Tests: audio editor interactions and rendering.
- Exit: audio editor runs entirely on `UiBuilder`.

### Stage 9 — MIDI editor

- Port the MIDI editor: note model, geometry, paint, drag/resize, velocity
  lane, audition, bottom panel.
- Delete the MIDI-editor portion of the legacy view.
- Tests: MIDI editor interactions and rendering.
- Exit: MIDI editor runs entirely on `UiBuilder`.

### Stage 10 — Device editor

- Port the device chain, parameter cards, stock bodies, EQ, browser, plugin
  kind UI, and the guest panel renderer.
- Delete the device-editor portion of the legacy view.
- Tests: device browser/editor interactions.
- Exit: device editor runs entirely on `UiBuilder`.

### Stage 11 — Bottom panels and extension surfaces

- Port the core bottom-panel registry and extension bottom panels to
  `UiBuilder`; migrate `BottomPanelExtension` and `AudioSubEditorExtension`
  drawing to the builder (guest device panels may remain guest leaves).
- Delete the legacy panel path.
- Tests: panel compositing, registry, clipboard.
- Exit: bottom panels and extension panels run on `UiBuilder`.

### Stage 12 — Windows and remaining views

- Port settings, project picker, render mixdown, DSP load, recovery/notification
  overlays, and every remaining `Window`/`Area`.
- Delete the remaining legacy view code.
- Tests: settings layouts, picker, render, notifications.
- Exit: no application view uses `egui::Ui`.

### Stage 13 — Remove the legacy path

- Delete `NotwigUi`, the legacy `show` implementation, the full-screen guest
  leaf, and obsolete host adapters.
- Remove `egui::Ui` from `notwig-ext-core`.
- Update architecture, extension, UI-builder docs, and crate READMEs.
- Run fmt, clippy, and the full test suite.
- Exit: one entrypoint, all regions on `UiBuilder`, legacy code gone.

## Verification per stage

- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `rg "egui::Ui" crates/notwig-ui crates/notwig-ext-core` decreases every
  stage and is empty at Stage 13.
