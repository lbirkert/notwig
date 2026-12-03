# Broken app: legacy → extension/UiBuilder parity audit

Status: **in progress**. This file records visuals and interactions that exist in
the pre-migration application but are missing, changed, or not wired correctly
in the extension-based `UiBuilder` application. It is an audit, not a fix list
with implementation decisions.

## Baseline and method

- Old working copy: `/home/dev/Coding/notwig-old`, checked out at `591cabe`
  (`refactor: make the builder shell the only app entrypoint`). This is the last
  commit that still contains both the old full-screen egui views and the first
  generated builder regions.
- New working copy: `/home/dev/Coding/notwig`, including the current uncommitted
  migration changes.
- Comparison is file-by-file. Where a builder region existed in the old tree,
  that region is the primary reference. The old legacy modules are used as the
  reference for interactions that were never ported into the builder at all.
- "Old" below means `../notwig-old`, "new" means the current working tree.

Legend:

- **Regression** — old builder behavior is missing or different in the new tree.
- **Never ported** — old legacy egui behavior was never available through the
  builder API.
- **Partial** — a simplified version exists, but important visuals or
  interactions are absent.

## 1. Shell

### 1.1 `views/shell/region.rs` is not an exact port (Regression)

The new shell region is close to the old one, but it is not an exact port. The
full `diff -u` between old and new shows these behavioral/visual changes:

1. **Extra root column wrapper.**
   - Old: `draw()` lays out directly in the supplied `UiBuilder` and returns it.
   - New: `draw()` creates `let mut ui = root.column(0.0, Padding::ZERO)` and
     returns `root.add(ui)`.
   - Effect: every shell child is nested one layout level deeper. Sizing,
     clipping, overlay coordinates, and overflow behavior can differ from the
     old shell even when the leaf code is unchanged.
2. **App bar row padding changed.**
   - Old: `bar.row(6.0, Padding::symmetric(10.0, 4.0))`.
   - New: `bar.row(6.0, Padding::symmetric(10.0, 2.0))`.
   - Effect: project label and close button sit 2 px higher/lower depending on
     layout, and the app bar content height changes.
3. **Status bar separator replaced by a spacer.**
   - Old: `row.separator()` between the info and device icons.
   - New: `row.spacer(vec2(1.0, 24.0))`.
   - Effect: the visible separator line is gone.
4. **Icon button layout changed.**
   - Old: selected background, then `label_with_style` at the normal label
     position.
   - New: selected background, `label_centered(..., size)`, plus
     `set_min_size(size)`.
   - Effect: glyph centering and hit/allocate size differ from the old shell.
     This changes every transport button, status icon, and top-bar icon.
5. **Explicit minimum sizes added throughout.**
   - New adds `set_min_size` to the status bar, app bar, top bar, FILE button,
     engine panel, FILE menu, render-progress bar, and DSP chart.
   - Old relied on child content/stack sizing.
   - Effect: widgets can no longer shrink below the forced size, and overflow
     behavior differs. The FILE menu is especially sensitive because it sets
     its minimum before adding the Settings/Render entries.
6. **Drawing API renamed.**
   - Old: `rect_filled`, `rect_stroke`, `line`.
   - New: `paint_rect_filled`, `paint_rect_stroke`, `paint_line`.
   - Effect: need to verify these helpers preserve the old paint-only semantics;
     if any helper participates in layout, the shell diverges.
7. **New recovery window added.** This is new behavior, not in the old shell.
   It is not a regression, but it means the new shell is not byte-for-byte the
   old one.

### 1.2 Shell visuals/interactions from the legacy shell that are still absent

The following exist in the old legacy shell modules but are not represented in
the builder shell region (old or new). They are **Never ported** unless noted.

#### App bar (`old views/shell/app_bar.rs`)

- Window drag region: dragging the app bar starts a native window drag.
- Double-click app bar toggles maximize/restore.
- Project card has a hover state, rounded border, and clips/truncates the name.
- Close button has a hover background, hover color change, and hand cursor.
- Hovering the project card shows the full bundle path as a tooltip.
- Close button tooltip (`Close project`).
- Brand mark image plus `NOTWIG` wordmark centered in the app bar.
- 1 px bottom border (`GRID_STRONG`) separating the app bar.

#### Top bar (`old views/shell/top_bar.rs`)

- FILE menu:
  - custom drawn `FILE` card with hover background and border;
  - icon rows with `SubMenu` for **Recent Projects** (disabled empty state,
    per-project entries);
  - New Project, Open Project, Save Project, Save As;
  - browser-only **Download Project**;
  - Import Audio…, Settings…, Render Mixdown… with icons;
  - submenu arrow rendering and hover colours.
- Transport:
  - play/pause, stop, record, loop, metronome buttons with tooltips;
  - record button has a distinct red active style and hover style.
- Engine section:
  - CPU indicator drawn as a chip icon plus a filled bar, not a text button;
  - click CPU meter opens DSP window;
  - tempo `DragValue` with range 20–400, speed 0.1, fixed 2 decimals, tooltip
    `Tempo (BPM)`;
  - time-signature numerator `DragValue` with range 1–32;
  - denominator `ComboBox` with values 1/2/4/8/16/32;
  - bar.beat.sixteenth.tick readout and time readout as two stacked lines;
  - master stereo meter on the right;
  - engine area context menu: Stop playback, Start audio engine (when
    stopped), Stop audio engine, Restart audio engine, Audio settings…
- FILE menu closes on Escape.

#### Status bar (`old views/shell/status_bar.rs`)

- Tooltips on the info, device, and clip/MIDI icons.
- Separate hover vs selected background colours for footer icons.
- Hide/Show Device Editor action has a tooltip and is frameless.
- Vertical separator between the info icon and the editor icons.

#### Notifications and overlays (`old views/shell/overlays.rs`)

- Notification cards show an indeterminate moving progress bar when
  `note.indeterminate`.
- Notification cards show an animated `ProgressBar` when `note.progress` is
  present.
- Notification message text is coloured by severity.
- Render progress overlay shows a percentage (`show_percentage`) and has
  anchor/order behavior.
- Audio-device-lost overlay includes a second explanatory line
  ("Playback is paused. Reconnect the device or choose another output…").
- Overlays are anchored (`RIGHT_TOP`, `CENTER_TOP`) while the builder version
  hard-codes screen-space rectangles.

#### Splash (`old views/shell/splash.rs`)

- Full-screen startup splash with fade-in/out opacity.
- Brand image plus large `NOTWIG` wordmark.
- Accent rule and `DIGITAL AUDIO WORKSTATION` subtitle.
- The new builder shell has no equivalent startup splash.

#### Panels and window chrome

- Legacy bottom panels were resizable/collapsible with drag handles and
  collapse thresholds (`views/panel.rs`). The builder shell uses fixed heights.
- Legacy windows have native egui window chrome: title bar, close button,
  resizing, anchors, and per-window open state. The builder `draw_window` uses
  a custom fixed rectangle and only persists its rect.
