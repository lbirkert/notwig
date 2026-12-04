# Broken app: legacy → extension/UiBuilder parity audit

Status: **audit complete for this comparison pass**. This file records visuals
and interactions that exist in the pre-migration application but are missing,
changed, or not wired correctly in the extension-based `UiBuilder` application.
It is an audit, not a fix list with implementation decisions.

## Baseline and method

- Old working copy: `/home/dev/Coding/notwig-old`, checked out at `591cabe`
  (`refactor: make the builder shell the only app entrypoint`). This is the last
  commit that still contains both the old full-screen egui views and the first
  generated builder regions.
- New working copy: `/home/dev/Coding/notwig`, audited through the text-editing
  and pixel-harness commits that follow the first migration commit.
- Comparison is file-by-file. Where a builder region existed in the old tree,
  that region is the primary reference. The old legacy modules are used as the
  reference for interactions that were never ported into the builder at all.
- "Old" below means `../notwig-old`, "new" means the current tree.
- This is a source-level audit. It does not claim that every item was exercised
  in a live GUI session; rendering and interaction claims are backed by the
  old/new code paths and the old/new tests cited in each section.

Legend:

- **Regression** — old builder behavior is missing or different in the new tree.
- **Never ported** — old legacy egui behavior was never available through the
  builder API.
- **Partial** — a simplified version exists, but important visuals or
  interactions are absent.

## Fix log

The following audit findings have been addressed since this audit was written.
Checked against the current tree:

- **Toolkit**: scroll areas, grids, collapsing headers, menus, frames/groups,
  windows, areas, panels, modals, popups, tooltips, hyperlinks, image buttons,
  color swatches, resize handles, text hints/password/character limits, widget
  metadata, focus traversal, keyboard activation, cursor icons, scroll offsets,
  and clipping now exist. See `plan/EGUI_PARITY.md` and the pixel harness in
  `crates/notwig-app/tests/ui_pixels.rs`.
- **Shortcuts**: searchable editor rows, rebinding capture, removal, cancel,
  and reset are wired; capture assigns and persists the pressed chord.
- **Bottom panels**: the active editor panel is resizable with a persisted
  height; the left sidebar is resizable with a persisted width.
- **Command palette**: the full matching list scrolls and keeps the selection
  visible; the layout no longer reserves the whole panel via a spacer.
- **Project picker**: every saved project is reachable through a scroll area.
- **Notifications/help**: determinate and indeterminate notification bars,
  render percentage, and a scrollable help window are restored.
- **Arranger**: the track tree indents children, draws ancestor colour
  strips, persists collapsed groups, and exposes collapse/expand twisties.
  Track headers can be dragged vertically to reorder with a
  drop-target line and `MoveTrack` emission. The track-header width is dragged from a 6 px handle and
  persisted, and a bottom horizontal scrollbar pans the shared timeline
  viewport with a proportional thumb. Clip and track context menus exist; group clip drags emit
  `MoveClips`; track rows are published for drop targeting; the playhead only
  draws while playing; target-track lookup accounts for the ruler. Track
  headers show a colour strip, Lucide kind icon, clipped name, selection
  outline, and dimmed inactive styling.
- **Track info**: record arm, input clear, monitor mode, and color swatches
  emit their intents; the arranger header exposes record arm.
- **MIDI editor**: double-click creation uses the editor viewport.
- **Audio/MIDI editors**: Cmd/Ctrl copy, cut, paste, duplicate, delete, and
  select-all act on the editor selection and emit `SetClipSlices` or
  `EditMidiNotes`. Arrow keys nudge MIDI notes by the snap grid (time) and one
  semitone (pitch), audio gain points in time/value, and automation points in
  time/value.
- **Audio editor**: clip start/end trim handles sit outside the waveform, and
  slice start/end grips use the same snap grid with Alt bypass; trims emit
  `SetClipRange` or `SetClipSlices`. The gain surface supports selecting,
  adding, dragging, and deleting curve points with snapping, previewing via
  `PreviewClipGainCurve` and committing through `SetClipGainCurve`. The panel
  has a ruler with bar labels, loop/time-selection bands, a playhead marker,
  snap enable/level controls, and horizontal scroll controls.
- **MIDI editor**: the panel now has a ruler with bar labels, loop and
  time-selection bands, a playhead marker, a piano keyboard strip, and compact
  snap/scroll controls.
- **Automation editor**: points can be selected, added by double-click,
  dragged in time/value, and deleted; edits commit through
  `SetAutomationCurve`. The arranger shows automation lane rows under tracks
  when enabled, paints their labels/curves, toggles them from the track menu,
  and opens the editor on lane double-click. The track context menu creates
  volume/pan/mute/solo lanes with default curves.
- **Sidebar**: device info shows an enabled/bypassed/deactivated status,
  compact power/bypass chips, up to twelve formatted parameters, four EQ band
  cards with selection/type/frequency/gain/Q/enable actions, and a collapsible
  spectrum analyzer with Pre/Post and resolution/speed/tilt/range controls.
- **Sidebar**: clip info shows payload type, a muted-state power chip, hinted
  name field, start/end/length drag fields, colour swatches, audio metadata
  (gain, source duration, fades, slices), and MIDI note counts. Track info
  includes a compact mixer with a vertical volume
  fader, pan slider, coloured mute/solo toggles, stereo peak meters, and a
  peak/clip readout. The info panel honours the show/hide toggle, fills its resizable
  width, scrolls vertically with persisted offset, shows a painted collapse
  handle, and collapses below the drag threshold with a `Drag left to collapse`
  tooltip.
- **Render/DSP windows**: windows are draggable and corner-resizable; render
  has format/bit-depth selectors and exact start/end drag fields with Escape
  close; DSP has a responsive chart, horizontal stat cards, Escape close, and
  the shared resize handle.
- **Shell overlays**: notification cards include determinate/indeterminate
  bars, render progress includes percentage/cancel, engine crashes offer a
  restart action, and device-lost overlays include a second explanation line
  plus retry/settings actions. Overlays share right-top/center-top anchors.
- **Shell bars**: app bar has a bordered project card with path tooltip, close
  tooltip, brand mark, and bottom border; top-bar transport buttons have
  tooltips and a red recording overlay; status-bar icon separators and tooltips
  are restored.
- **Settings window**: content scrolls with a persisted offset, Escape closes
  the window, and a title-bar close action is available. Shortcut
  capture/rebinding, audio channel add/remove/rename,
  master output selection, extension import/reload/enable/uninstall actions,
  and extension index listing/add/remove/refresh are present.
- **Device editor**: selected device bypass/active toggles are present. Devices
  can be dragged between chain slots with a live drop-target line, and the
  reorder controls remain as an accessible fallback.

Still open from this audit: the remaining region-specific chrome described
below.

## Status summary

| Area | Status | Main gap |
| --- | --- | --- |
| Shell region | Regression | Not an exact port (root column, app-bar padding, separator, icon centering, min sizes) |
| Shell legacy app/top/status bars | Never ported | Window drag, FILE menu/recent projects, ENGINE context menu, master meter, tooltips |
| Sidebar / info | Never ported | Track I/O/monitor/fader/meters/color, clip ranges/colors, EQ/analyzer/device params |
| Arranger | Never ported | Track tree/headers/drag/context menus, clip chrome/group drag, automation lanes, navigation/scroll |
| Audio editor | Never ported | Clip chrome, slice gestures/preview, gain curve editing, edit shortcuts, ruler/snap/scrollbar |
| MIDI editor | Never ported | Keyboard strip, pitch shading, start/end resize, audition, keyboard editing, ruler/navigation |
| Automation editor | Never ported | Entire editable line editor and lane creation; current is a read-only preview |
| Device editor | Never ported | Device cards/chain/nesting, drag/reorder, plugin params/search, real EQ, browser actions |
| Settings | Never ported | Audio I/O channels, shortcuts editor, extension cards/index manager |
| Bottom panels | Regression | Resizable/collapsible panels and core panel registry removed |
| Windows/overlays/palette | Partial | Rich help/render/DSP/picker/browser/notifications, command list scrolling |
| App wiring | Partial | Editor keyboard actions, device drag lifecycle, track-row hit data, context menus |
| Toolkit | Partial | ScrollArea/grid/menu/panels/window/popup/tooltip and timeline widgets missing |
| Non-UI crates | Unchanged | No diff against the old tree |

## 0. Repository-wide coverage

At the time of this audit, `git diff 591cabe..HEAD` touches 167 files, 5,210
insertions and 26,895 deletions. The changed areas are:

- `crates/notwig-ext/notwig-ext-core`: 139 files (views, tests, state, widgets).
- `crates/notwig-app`: 14 files (UI host/renderer, recovery wiring, showcase,
  tests).
- `crates/notwig-ui`: 7 files (builder, layout tree, widgets, palette, tests).
- `crates/notwig-ext/notwig-ext-api`: 3 files (text-state export).
- `crates/notwig-ext/notwig-ext-macros`: 1 file (generated `AppUiState` name).
- `docs/`, `plan/`, `README.md`, `Cargo.lock`.

These crates have **zero** diff against the old tree and therefore do not
contain migration regressions:

- `crates/notwig-core`
- `crates/notwig-engine`
- `crates/notwig-project`
- `crates/notwig-rack`
- `crates/notwig-ext/notwig-ext`
- `crates/notwig-ext/notwig-ext-devices`
- `crates/notwig-ext/cargo-notwig-ext`

So the rest of this document focuses on `notwig-ext-core`, `notwig-app`,
`notwig-ui`, and the extension API surface. Anything outside those paths is
unchanged from the old state.

Changed files that were reviewed but are not app-visual parity work:
`README.md`, `Cargo.lock`, the GitHub workflow, the `ui_showcase` examples and
`crates/notwig-app/src/ui_showcase.rs` (developer showcase), and
`docs/03_development/31_host_owned_ui.md` (architecture/toolkit documentation).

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

## 2. Sidebar / info panel

Reference: old `views/info/mod.rs`, `track.rs`, `device.rs`, `common.rs`,
`audio_clip.rs`, `midi_clip.rs`, `files.rs`, `time.rs`; old builder
`info/region.rs`.

The current `info/region.rs` is an exact port of the **old builder** region
(only `paint_*` renames and `set_min_size` added). The old builder region was
already much smaller than the legacy info panel, so the following are still
missing.

### 2.1 Panel chrome and navigation

- [ ] Collapsible/resizable left info panel. Legacy used a fixed 250 px
  `SidePanel`, an explicit 10 px collapse handle, and the tooltip
  `Drag left to collapse`. Current is a fixed 250 px stack with no handle;
  hiding only works from the status bar command.
- [ ] Vertical `ScrollArea` around clip/device/time content and around the
  track device list. Current content simply overflows.
- [ ] Scroll area for long multi-selection lists.
- [ ] The legacy `show_info` toggle preserves panel focus/width behavior when
  reopened; verify the builder does not lose/duplicate content.

### 2.2 Track info

- [ ] Track-kind heading (`AUDIO TRACK`, `INSTRUMENT TRACK`, `GROUP TRACK`,
  `FX TRACK`, `MASTER TRACK`) that dims when the track is inactive.
- [ ] Power/active icon button in the heading row with
  `Activate track` / `Deactivate track` tooltips.
- [ ] Track color swatch row: 30 preset colors plus an explicit `×` inherit
  swatch, selected outline, and `SetTrackColor` emission.
- [ ] Multiline comment editor with `Add a note for this track` hint and
  `desired_rows(4)`. Current uses a single-line text edit.
- [x] Audio input selector:
  - [x] named inputs from Audio Settings;
  - [x] `Stereo` / `Mono` labels;
  - [x] `No inputs configured in Audio Settings.` empty state;
  - [x] `Clear input` action;
  - [x] emits `SetTrackInput`.
- [x] Monitor mode selector with `Disabled` / `Enabled` / `Low Latency`.
  Emits `SetTrackMonitorMode`.
- [x] Device list rows:
  - [x] per-device power/bypass icon;
  - [x] selected state using the current selection group;
  - [x] additive selection with Command/Shift;
  - [x] `No devices on this track.` empty state;
  - [x] chain latency readout (`Chain latency …`).
- [x] Multi-track selection list and primary selection switching.
- [ ] Record-arm button with tooltip and armed styling. Emits
  `SetTrackRecordArm`.
- [ ] Mixer row with coloured `S` and `M` toggles (solo accent, mute playhead
  colour), not plain checkboxes/buttons.
- [ ] Custom pan slider with horizontal resize cursor, centre line, orange
  handle, and drag value.
- [ ] Peak readout above the meter: dB value, red clip colour, click-to-reset,
  `Peak since reset (click to reset)` tooltip.
- [ ] Vertical volume fader and stereo meters with dB scale labels
  (`0, 6, 12, 18, 24, 30, 36, 48, ∞`), fill, handle line, and value text.
- [ ] Multi-track selection list and primary selection switching.

### 2.3 Device info

- [ ] Power/bypass icon and device name/type header.
- [ ] `Enabled` / `Disabled (bypassed)` / `Deactivated` status text with
  accent colour when enabled.
- [ ] EQ-specific info:
  - [ ] four band cards with enable toggle, band-type label, selected highlight;
  - [ ] `freq · gain · Q` readout per band;
  - [ ] collapsible `Spectrum Analyzer` with Pre/Post, Resolution, Speed, Tilt,
    and Range controls.
- [ ] Generic device info: up to 12 parameters with physical unit formatting
  and right-aligned values. Current sidebar device view only shows bypass and
  active checkboxes.
- [ ] Device-name fallback to the registry spec name.

### 2.4 Clip info

- [ ] Header title by payload (`AUDIO CLIP` / `MIDI CLIP`) that dims when
  muted.
- [ ] Power/mute icon button with tooltip.
- [ ] Clip name text edit with `Clip name` hint.
- [ ] Start / End / Length draggable numeric fields, formatted as bars/beats,
  with minimum-length clamping and `SetClipRange` emission.
- [ ] Clip color swatch row and `SetClipColor`.
- [ ] Audio source info: duration plus fade-in/fade-out seconds
  (`files.rs::audio_source_info`).
- [ ] Audio gain slider (current has this, but verify range −48…+12 dB and
  drag handling).
- [ ] MIDI note count.
- [ ] Audio slice count.
- [ ] Duplicate/Delete actions (current has these; verify they still render
  after the new sections and emit the same intents).

### 2.5 Time selection info

- [x] Start/End/Length, lane count, and per-track name/kind are present.
- [ ] Verify the current labels use the legacy monospace/uppercase emphasis and
  that the time selection still appears when `selection.time` is set through
  the arranger.

### 2.6 Ported but must be checked

- [ ] Track rename, active, volume, pan, mute, solo, comment, device list.
- [ ] Clip rename, mute, audio gain, duplicate/delete.
- [ ] Device bypass/active.
- [ ] Multi-selection lists for tracks, devices, and clips.
- [ ] All text edits currently emit an intent on every frame where the local
  string differs from the document. Check for focus loss / repeated undo
  entries / cursor jumps.

## 3. Arranger

Reference: old `views/arranger/mod.rs`, `clip.rs`, `navigation.rs`,
`preview.rs`, `selection.rs`, `track.rs`, `track/header.rs`, `track/lane.rs`,
`track/menu.rs`, `track/drop.rs`, `track/automation.rs`; old builder
`arranger/region.rs`.

The current `arranger/region.rs` is an exact port of the old builder region
(only `paint_*` renames and `set_min_size` added). The old builder region was a
minimal arranger. The legacy arranger is not ported.

### 3.1 Layout and navigation

- [ ] Resizable track-header width (`MIN_HEADER_W 160` … `MAX_HEADER_W 520`)
  with a 6 px resize handle, resize cursor, and persisted width. Current is a
  fixed 230 px `HEADER_WIDTH`.
- [ ] Vertical scroll area for tracks, including master-track pinning and
  filler space.
- [ ] Horizontal scrollbar (`timeline_scrollbar`) and scroll offset persistence.
- [ ] Mouse-wheel / pinch / middle-drag pan and zoom (`handle_navigation`).
- [ ] Track row height and ruler height from the old layout (`ROW_H 64`,
  `RULER_H 38`, scrollbar 18); current uses fixed 64 / 28.
- [ ] Adaptive beat grid: bar lines plus beat lines, with snap-aware subdivision
  and highlighted bars. Current only draws bar lines.
- [ ] Ruler `BeatStrip` interaction:
  - [ ] click ruler to set play start;
  - [ ] Shift+drag ruler to set loop range;
  - [ ] visible play-start marker;
  - [ ] loop range and time-selection markers;
  - [ ] playhead only while playing (legacy), current always draws it.

### 3.2 Track headers and track tree

- [ ] Nested track tree with indentation, ancestor colour strips, and
  collapse/expand twisty.
- [ ] Master track pinned at the bottom of the visible lane list.
- [ ] `+ Add track` row with context menu for audio, instrument, and group
  tracks. Current only has `+ Audio` and `+ Instrument` buttons; no group and
  no context menu.
- [ ] Track header colour strip, track-kind icon, clipped name, selection
  styling, and dimmed inactive state.
- [ ] Record-arm `R`, mute `M`, and solo `S` as small coloured toggles with
  tooltips. Current uses text buttons that change to `M*` / `S*`.
- [ ] Automation-lane menu button per track with
  `Show active automation lanes` / `Hide automation lanes`.
- [ ] Per-track volume fader and stereo meter in the header.
- [ ] Track drag/reorder:
  - [ ] drag handle and grabbing cursor;
  - [ ] drop target line and nesting indent;
  - [ ] reparent/insertion-index calculation;
  - [ ] `MoveTrack`.
- [ ] Track double-click opens the device editor.
- [ ] Track context menu:
  - [ ] show/hide automation lanes;
  - [ ] automate track parameter submenu;
  - [ ] group selected tracks;
  - [ ] add audio/instrument/group track;
  - [ ] delete track.
- [ ] Shift-click range selection and Command-click additive selection.

### 3.3 Clips

- [ ] Clip chrome / selection / muted styling, clip name, and payload colour.
- [ ] Recording-take clip rendering.
- [ ] Audio waveform preview inside clips and MIDI note preview inside clips.
- [ ] Clip context menu: Mute/Unmute, Duplicate, Split at playhead, Delete.
- [ ] Double-click clip name to rename; double-click header to open editor.
- [ ] Drag clip body to move, with cross-track compatibility checks and
  `MoveClip`.
- [ ] Trim-start and trim-end handles with resize cursor and `SetClipRange`.
- [ ] Group drag of multiple selected clips with clamped starts and
  `MoveClips`.
- [ ] Drag preview/ghost and drop-target highlighting.
- [ ] Double-click empty lane creates a 4-beat MIDI clip; audio asset submenu
  to insert an audio asset.
- [ ] Time-range selection by dragging the lower half of a lane; Shift bypasses
  snap; selection markers are drawn per selected lane and in the ruler.
- [ ] Bar-selection body drag and start/end edge drag with `MoveTimeSelection`
  and `EditClipRange`.
- [ ] Marquee selection / clip multi-selection (only time selection is present
  now).

### 3.4 Automation lanes

- [ ] Automation lane rows under tracks: label, bipolar `±` / `0..1` marker,
  baseline, curve points, and scroll/clip rect.
- [ ] Double-click automation lane opens the automation editor.
- [ ] Track menu `Automate track parameter` submenu.

### 3.5 Ported but must be checked

- [ ] Clip body move, end-handle resize, time selection, double-click create,
  and track add are present but were reimplemented directly in
  `BuilderArrangerRegion`; verify snapping, Alt/Shift behavior, coordinate
  conversion, and multi-selection.
- [ ] Playhead drawing: old legacy only drew it while playing; current always
  draws it. Decide which behavior is intended.
- [ ] `drag_preview` is still prepared by `AppUiState::prepare_frame`, but the
  current arranger region does not draw the old `draw_drop_preview` painter.
- [ ] Track row rects are not registered in `track_rows` in the current region;
  the sidebar/device drop code that depends on `row_rect`/`track_at` will not
  work.
- [ ] Current clip move computes target track from `(pos.y - area.top()) /
  ROW_HEIGHT`, ignoring the ruler and nested track order; verify it matches
  the visible lane under the pointer.

## 4. Audio editor

Reference: old `views/audio_editor/panel.rs`, `actions.rs`, `curve.rs`,
`navigation.rs`, `panel/range_selection.rs`, `panel/slice_gestures.rs`,
`panel/slice_paint.rs`, `geometry.rs`, `model.rs`, `state.rs`; old builder
`audio_editor/region.rs`.

Current `audio_editor/region.rs` is an exact port of the old builder region
(only `paint_*` renames and `set_min_size` added). The old builder region was a
minimal editor; the legacy editor is not ported.

### 4.1 Panel and timeline chrome

- [ ] Resizable/collapsible bottom panel (default 420, min 120, max 700,
  collapse 180) with drag handle and `Drag down to close` tooltip.
- [ ] Fixed header/content split (`CLIP_HEADER_W 120`, ruler 38, lanes,
  scrollbar 18).
- [ ] Ruler `BeatStrip` with loop range, time selection, play start, and
  playhead.
- [ ] Snap controls (`snap_controls`) and horizontal scrollbar for the editor
  viewport.
- [ ] Navigation pan/zoom for the clip editor viewport.
- [ ] Placeholder panel when no clip is selected (`Select an Arrangement Clip
  to edit.` with panel chrome).

### 4.2 Waveform, slices, and clip chrome

- [ ] Waveform drawing with preview range, per-slice waveform, colours, labels,
  and source name.
- [ ] Slice body click/drag selection with additive Command/Shift.
- [ ] Slice move with group movement and clamping to clip start.
- [ ] Slice trim-start / trim-end handles with resize cursor, drag preview, and
  snap/Alt behavior.
- [ ] Slice drag preview and `preview_range`.
- [ ] Slice context/selection paint and selected-slice highlighting.
- [ ] Clip edge trim handles (`ClipChrome`) for clip start/end with
  `SetClipRange`.
- [ ] Audio drop preview inside the editor.

### 4.3 Range/bar selection

- [ ] Background drag creates a local time selection.
- [ ] Bar selection can be moved by dragging its body, with grab/grabbing
  cursors.
- [ ] Start/end edge drag resizes the bar selection.
- [ ] Selection is drawn with the legacy fill/stroke and ruler markers.
- [ ] `MoveTimeSelection` / local range clamping.

### 4.4 Gain/curve sub-editor

- [ ] Editable gain curve: add/move/delete points, select points, value labels,
  line editor snap, and `SetClipGainCurve`.
- [ ] Preview callbacks `PreviewClipGainCurve` / `PreviewClipPanCurve`.
- [ ] Clip gain waveform and value formatting (`+x.xx dB`).
- [ ] Pan curve support (state/intents exist).
- [ ] Curve edit actions: copy/cut/paste/duplicate/delete/select all with
  clipboard type checks.
- [ ] `Gain` tab currently only paints a read-only polyline; it has no pointer
  interaction.

### 4.5 Editing actions and clipboard

- [ ] Keyboard copy/cut/paste/duplicate/delete/select all while the audio
  editor has focus.
- [ ] Clipboard validation (`Clipboard belongs to another editor`,
  `Clipboard contains devices`, `Clipboard is empty`).
- [ ] Paste target from bar selection/playhead.
- [ ] `InsertAudioClip` / slice insertion workflows.
- [ ] `handle_clip_editor_actions` is no longer called from the builder region.

### 4.6 Extension audio sub-editors

- [x] Sub-editor selector, extension guest leaf, and focus forwarding exist.
- [ ] Check that clicking the leaf requests keyboard focus; legacy requested
  focus on click and routed keyboard/clipboard events. Current focus is hover
  based in `bottom_panel`/text leaf code.
- [ ] Check extension sub-editor clipboard behavior (`ctx.copy_text` path in
  the old legacy panel).

### 4.7 Ported but must be checked

- [ ] Slice body move/trim, range selection, gain curve paint, extension leaf,
  and waveform columns are present in the builder but were reimplemented.
- [ ] Current slice width is derived from source samples and tempo (`slice_beats
  = seconds * tempo / 60`) and clamped by `duration`; verify it matches the
  old `slice_geometry`/`source_duration` math, especially at non-1:1 tempo or
  with silent prefixes.
- [ ] Current `wave_rect` is positioned from `ui.min_rect().min` plus fixed
  offsets, not from a measured header; check overlap with the header at the
  actual shell height.

## 5. MIDI editor

Reference: old `views/midi_editor/panel.rs`, `actions.rs`, `geometry.rs`,
`model.rs`, `navigation.rs`, `panel/audition.rs`, `panel/note_drag.rs`,
`panel/paint.rs`, `panel/velocity_lane.rs`, `state.rs`; old builder
`midi_editor/region.rs`.

The current `midi_editor/region.rs` is an exact port of the old builder region
(only `paint_*` renames and `set_min_size` added). The old builder region was a
minimal piano roll; the legacy MIDI editor is not ported.

### 5.1 Panel and piano-roll chrome

- [ ] Resizable/collapsible bottom panel (default 440, min 160, max 800,
  collapse 220) with drag handle and tooltip.
- [ ] Piano keyboard strip (`KEY_WIDTH 56`) with white/black keys, hover/press
  feedback, and click-to-audition notes.
- [ ] Pitch-row shading for black/white keys across the note area.
- [ ] Ruler `BeatStrip` with bars/beats, loop range, time selection, play start,
  and playhead.
- [ ] `VELOCITY` lane header label and 0/1 value labels.
- [ ] Horizontal and vertical scrollbars, wheel/pinch pan and zoom, and
  `clamp_pitch_scroll`.
- [ ] Snap controls in the editor scrollbar row; updating `self.state.snap`
  from the editor.
- [ ] Initial pitch scroll based on the average note pitch. Current
  `BuilderMidiEditorRegion` never initializes `editor.pitch_scroll`, so a clip
  whose notes are not near C4 can open with an empty visible range.
- [ ] Placeholder panel (`Select a MIDI clip to edit.`) with panel chrome.

### 5.2 Notes

- [ ] Note color from the clip color, selection emphasis, border/shadow, and
  velocity indication.
- [ ] Note drag move with pitch change, multi-note group movement, snapping,
  clamping to clip bounds, and preview.
- [ ] Resize-start handle and resize-end handle. Current only has an end handle.
- [ ] Delete via double-click and via Delete shortcut.
- [ ] Create note at pointer with grid length and default velocity.
- [ ] Note context menu / note preview highlights while playing
  (`played_pitches`) and temporary preview highlights after audition.
- [ ] Arrow-key move selection (`move_selection_with_arrows`).
- [ ] Marquee selection with additive Command/Shift (current has basic marquee;
  verify additive and selected-note repaint).
- [ ] Select all, copy, cut, paste, duplicate, delete while the MIDI editor is
  focused, with `notwig-midi-notes` clipboard marker and type checks.
- [ ] Time-selection synchronization with the global arranger selection.
- [ ] Clip edge trim inside the MIDI editor (`ClipChrome` / `chrome_drag`).
- [ ] Playhead drawing and note audition while playing.

### 5.3 Velocity lane

- [ ] Stem + handle per note, selected width, click-to-set, drag-to-adjust,
  hover preview, and `EditMidiNotes` on release.
- [x] Basic velocity bars and drag are present in the builder.
- [ ] Check that the builder hit-test uses the correct note x positions and
  that it does not leave `velocity_drag` set when the pointer leaves the lane.
- [ ] Current builder preview fills the whole lane width instead of a
  per-note highlight; verify against legacy.

### 5.4 Ported but must be checked

- [ ] Current note move/resize/create/delete and marquee are reimplemented
  directly in `BuilderMidiEditorRegion`; verify against `note_drag.rs`.
- [ ] **Coordinate bug candidate:** double-click creation uses
  `state.ui.state.viewport.x_to_beat(pos.x, note_area.left())`, while note
  drawing uses `editor.viewport`. These are different viewports. The created
  note can land at the wrong time whenever the MIDI editor viewport differs
  from the arranger viewport.
- [ ] Current note hit-test uses `ROW_HEIGHT` from `geometry`; ensure it is the
  same row height used by `y_for_pitch` and that pitch scroll is applied
  consistently.
- [ ] Current `content_offset` is computed once and used for creation/drag;
  verify it matches `absolute_offset(clip.range.start, midi.content_start)` for
  clips with non-zero content start.
- [ ] Current note resize only resizes the end; check that start-trim from the
  legacy editor is intentionally deferred.
- [ ] Current `PreviewNote` fires on click only; verify note audition on drag
  start/end and while the transport plays.

## 6. Automation editor

Reference: old `views/automation/panel.rs`, `state.rs`, old builder
`automation/region.rs`; old arranger `track/automation.rs`.

The current `automation/region.rs` is an exact port of the old builder region
(only `paint_*` renames and `set_min_size` added). The old builder region is a
read-only preview, not an editor.

- [ ] Resizable/collapsible automation bottom panel (default 300, min 140, max
  650, collapse 120) with drag handle.
- [ ] Fixed header/content split (`HEADER_W 150`, ruler 32) and lane area.
- [ ] Ruler `BeatStrip` with loop range, time selection, play start, and
  playhead; ruler actions `SetPlayStart` / `SetLoopRange`.
- [ ] Header shows track name + parameter name (`track — parameter`) and the
  current curve value at the playhead.
- [ ] Draw the parent track content behind the curve: clip rectangles, MIDI
  notes, and audio waveforms.
- [ ] Editable line editor:
  - [ ] add point;
  - [ ] drag point/value;
  - [ ] delete point;
  - [ ] select points;
  - [ ] time/value snapping;
  - [ ] value formatting;
  - [ ] bipolar baseline/fill.
- [ ] Emit `SetAutomationCurve` when the curve is committed. Current region
  never emits it, so automation cannot be edited.
- [ ] Time selection and point selection state.
- [ ] Automation lane rows in the arranger with curve preview and
  double-click-to-open (see section 3.4).
- [ ] Clicking the arranger automation menu toggles visible lanes; current
  `automation_visible_tracks` is unused by the builder arranger.
- [ ] `crates/notwig-ext/notwig-ext-core/src/automation.rs` was deleted
  entirely. It contained automation parameter discovery
  (`automation_parameters`, `automation_parameter`), current-value lookup,
  `start_automation` (create/find lane and open editor), and
  `automation_parameter_menu` (`Show automation`). The current tree has no
  replacement, so automation lanes cannot be created from track/device menus.
- [ ] The `start_automation` default range (selection range or four bars from
  play start) and current-value clamping are gone.

## 7. Device editor

Reference: old `views/device_editor/mod.rs`, `card.rs`, `params.rs`, `eq.rs`,
`knob.rs`, `stock_body.rs`, `plugin_kind.rs`, `bracket.rs`, `browser.rs`,
`extension.rs`, `panel_render.rs`; old builder `device_editor/region.rs`.

The current `device_editor/region.rs` is an exact port of the old builder region
(only `paint_*` renames and `set_min_size` added). The old builder device editor
was already a stub; the legacy device editor is not ported.

### 7.1 Device chain

- [ ] Horizontal scrolling device chain with card widths from the spec
  (`card_width`), not a single column of buttons.
- [ ] Insertion points (`+`) between devices and after the last device.
- [ ] Nested container chains, chain tabs, and bracket/nesting lines.
- [ ] Device card layout:
  - [ ] drag handle;
  - [ ] power/bypass button;
  - [ ] name/type header;
  - [ ] collapse/expand on double-click;
  - [ ] plugin window button (`Open plugin window`);
  - [ ] plugin format tag (VST3/VST2/AU3/AU/CLAP/LV2).
- [ ] Device drag/reorder:
  - [ ] drag started on handle;
  - [ ] drop location between cards or on an arranger lane;
  - [ ] insertion line / row highlight;
  - [ ] `MoveDevice` and `MoveDevice` into another track.
- [ ] Device context menu: Copy device, Cut device, Paste device, Automate
  parameter, Deactivate/Activate, Remove device.
- [ ] Panel resize/collapse (`default_height 260`, resize handle,
  `Drag down to close`).
- [ ] Empty state: `Select an Arrangement Lane to edit.`

### 7.2 Parameter editors

- [ ] Stock Tool body: polarity L/R, Swap L/R, Volume, Gain, Pan, Width knobs.
- [ ] Stock Chain body: Wet Gain and Mix knobs.
- [ ] Generic parameter rows with formatted units and physical values.
- [ ] Plugin parameter editor:
  - [ ] search field with hint `Search parameters`;
  - [ ] clear button;
  - [ ] scroll area and per-row hover;
  - [ ] knob control (`knob.rs`) and value text;
  - [ ] context menu for automation;
  - [ ] `last_touched_param` tracking.
- [ ] Current builder shows at most 8 parameters as horizontal sliders and
  prints non-continuous values with `{:?}`.
- [ ] Parameter range/step/decimals and bool/enum controls are not respected.

### 7.3 EQ

- [ ] Real EQ response curve from the device parameters, with frequency/gain
  axes and band labels.
- [ ] Interactive band handles:
  - [ ] drag gain/frequency;
  - [ ] Q handle;
  - [ ] double-click band;
  - [ ] select band;
  - [ ] hover highlight.
- [ ] Shift/gain/range controls.
- [ ] Band enable, type combo, Q, gain, and frequency controls.
- [ ] Spectrum analyzer / real-time curve.
- [ ] Current builder paints a fixed sine wave labelled `EQ response` and
  shows the first eight parameters as sliders; it is not connected to EQ
  parameters.

### 7.4 Device browser

- [ ] `Add Device` window with search focus, search hint, selected row, and
  keyboard Up/Down/Enter/Escape.
- [ ] Stock / Extensions / Plugins sections and tags. Current builder window
  renders a simple text list.
- [ ] Device row hover/selection colours and pointer cursor.
- [ ] Scroll to selected row.
- [ ] Opening the browser from an insertion point inserts at that exact chain
  index; verify the builder passes `DeviceBrowserState.index`.
- [ ] Current `device_editor/browser.rs` only defines state; the window lives in
  `shell/region.rs` and does not implement keyboard selection or icons.

### 7.5 Extension device panels

- [x] Guest device panel leaf and frame painting exist.
- [ ] Current guest leaf is fixed at `300 × 120`; legacy device cards let the
  panel fill the card body and forwarded click/keyboard focus.
- [ ] Verify panel input focus, cursor icons, scroll, and clipboard events.

### 7.6 Ported but must be checked

- [ ] Selected device name/type, chain buttons, generic sliders, fake EQ, and
  guest leaf are present but were not a faithful device editor.
- [ ] Current chain buttons only list the main chain; nested chains are not
  shown or selectable.
- [ ] Current `SetParam` uses slider value converted to `ParamValue::F64`;
  verify against param kind, min/max, and unit conversion.
- [ ] Current parameter widget IDs are `device.param.{param_id}`; verify they
  remain stable across devices and do not collide.
- [ ] `AppUiState` no longer carries `expanded_chains`, `collapsed_devices`,
  `plugin_search`, `device_drag`, `device_insertions`, `eq_band`, `eq_range`,
  or `eq_drag`, so the corresponding interactions cannot be restored without
  re-adding state.
- [ ] `prepare_frame` no longer calls `finish_device_drag`, and the shell no
  longer calls `draw_device_drag_preview`; even if `MoveDevice` is emitted by a
  future UI, the old drag lifecycle is missing.

## 8. Settings

Reference: old `views/settings/mod.rs`, `audio.rs`, `audio_channels.rs`,
`extensions.rs`, `shortcuts.rs`; old builder settings window in
`views/shell/region.rs`.

Current `settings/mod.rs` only declares `audio`; `audio_channels.rs`,
`extensions.rs`, and `shortcuts.rs` are deleted. The builder settings window in
`views/shell/region.rs` still has three category buttons but only renders
simplified content.

### 8.1 Window chrome

- [ ] Resizable/movable settings window (legacy 1120×700 default, 900×500
  minimum, centered) with native close button, Escape close, and a scrollable
  content pane.
- [ ] 236 px settings sidebar with selected/hover background and pointer
  cursor.
- [ ] Current builder settings window is a fixed 900×620 custom rect with a
  `>` prefix for the selected category and no content scroll area.

### 8.2 Audio page

- [ ] Section headings (`Audio System`, `Inputs & Outputs`) and form-style
  select rows for driver, device, and sample rate.
- [ ] Device block size and high-latency project block size sliders with
  styled full-width rails, sample/ms readouts, and clamping.
- [ ] Apply/Revert actions with the current `audio_draft` and error/warning
  display.
- [ ] Inputs & Outputs channel editor:
  - [ ] add input/output channel;
  - [ ] name field;
  - [ ] left/right channel combos;
  - [ ] mono/stereo count;
  - [ ] remove channel;
  - [ ] master output selection;
  - [ ] `No named channels yet.` empty state.
- [ ] Current builder page has driver/device/rate buttons, block-size sliders,
  Apply/Revert, and error/warning text, but **no channel naming or master
  output UI**, even though `AudioSettingsValue.channels` and `master_output`
  are applied.
- [ ] Current page is not wrapped in a scroll area; long device lists can
  overflow the fixed window.

### 8.3 Shortcuts page

- [ ] Search field (`Search commands`), Reset Defaults button, and scrollable
  command list.
- [ ] Per-command shortcut chips with remove button and tooltip.
- [ ] `+` add-shortcut button, `Press keys…` capture state, and Cancel.
- [ ] Capture actually updates bindings and persists them.
- [ ] Current `AppUiState::capture_shortcut` is a stub:
  `self.shortcut_editor.capture = None;`. The builder Shortcuts page is only a
  flat list of current bindings and labels.
- [ ] Current `shortcut_editor` state exists but is not editable through the
  builder. `ShortcutEditorState.filter` was also removed, so the search state
  has no home.

### 8.4 Extensions page

- [ ] Extension cards with thumbnail, name, vendor, description, version,
  device count, size, target tags, install/update/uninstall, enable/disable,
  and error text.
- [ ] Filter tabs All / Available / Installed with counts.
- [ ] Loading and index-error states.
- [ ] Add `.ZIP` and Manage Indices actions.
- [ ] Manage Indices window: list index URLs, add, remove, refresh, loading
  state, errors.
- [ ] `SetExtensionEnabled`, `SetExtensionIndexes`, `RefreshExtensionIndex`,
  `InstallExtensionFromIndex`, `ImportExtensionZip`, `UninstallExtension`
  emissions. Current builder Extensions page only lists name/version/device
  count/status and errors; no actions.
- [ ] Current `AppUiState` removed `extension_index_input`,
  `extension_index_requested`, `extension_filter`, `show_extension_index_manager`,
  `pending_extension_replace`, extension image/icon caches, and
  `ExtensionFilter`.
- [ ] `settings/extensions.rs` test API (`extension_target_labels`,
  `extension_target_supported`, `extension_update_available`) is gone.

### 8.5 Ported but must be checked

- [ ] Audio settings builder page: verify driver changes reset device and
  sample rate to auto, device changes reset sample rate, and `block_size` is
  clamped above `low_latency_block_size`.
- [ ] Verify Apply sends `channels` and `master_output` unchanged even though
  the UI cannot edit them.
- [ ] Verify Revert restores `audio_draft` from `current`.
- [ ] Verify settings window closes when the project/shell changes and that
  `show_help`/`settings_open` do not overlap incorrectly.

## 9. Bottom panels and extension surfaces

Reference: old `views/panel.rs`, `views/panel_registry.rs`,
`views/bottom_panel.rs`, old builder shell heights.

- [ ] Core bottom-panel registry (`CORE_BOTTOM_PANELS`, `core_bottom_panel`,
  `core_panel_id`, `test_api::core_bottom_panel_descriptors`). The file
  `views/panel_registry.rs` is deleted; the shell now hardcodes editor
  selection.
- [ ] Resizable panel configuration:
  - [ ] `default_height`;
  - [ ] `min_height` / `max_height`;
  - [ ] `collapse_height`;
  - [ ] drag handle and `Drag down to close` tooltip;
  - [ ] reset stored height after collapse.
- [ ] Device editor panel fixed 240 px (`DEVICE_EDITOR_HEIGHT`), audio/MIDI/
  automation 200 px (`AUDIO_EDITOR_HEIGHT`), extension panel 300 px
  (`EXTENSION_PANEL_HEIGHT`). None are user-resizable.
- [ ] Extension bottom panel:
  - [ ] resizable 300 default / 100 min / 800 max / 160 collapse;
  - [ ] click requests keyboard focus, forwards keyboard and clipboard events;
  - [ ] drag handle.
  Current builder renders a fixed 300 px panel with a plain `Extension Panel`
  heading and `Close` button, and the guest leaf sets focus from pointer hover.
- [ ] `extension_panel_keyboard` is set by hover in the leaf and consumed by
  shortcuts; verify keyboard focus does not follow the pointer unexpectedly.
- [ ] Core editor panels are composed by `BuilderShellRegion`, not by the
  bottom-panel extension point; package/core bottom-panel registration is no
  longer exercised by the app.
- [ ] Serialized/persisted panel sizes and collapse state are not restored.

## 10. Shell windows, overlays, command palette

Reference: old `views/shell/overlays.rs`, `command_palette.rs`, `help.rs`,
`drag_drop.rs`, `splash.rs`; old `views/render.rs`, `dsp.rs`,
`project_picker.rs`; old builder shell windows.

### 10.1 Notifications and overlays

- [ ] Notification cards with severity-coloured message text (builder does this)
  plus indeterminate moving bar and/or animated progress bar (missing).
- [ ] Notification ordering with render progress offset.
- [ ] Render progress overlay anchored right-top, with percentage.
- [ ] Engine-crash overlay with restart action.
- [ ] Audio-device-lost overlay with second explanatory line and
  Retry/Audio settings actions.
- [ ] Builder overlays use hard-coded screen rectangles instead of
  `Area::anchor(Align2::RIGHT_TOP/CENTER_TOP)`, so they do not follow
  right/center alignment on resize.
- [ ] Notification expiry still runs in `prepare_frame`; verify it uses the
  same time source and dismiss behavior.

### 10.2 Command palette

- [ ] Full scrollable list (`ScrollArea::vertical().max_height(300)`) of all
  matching commands. Current builder list uses `.take(10)`.
- [ ] Disabled-command hover text (`Not available in the current context`).
- [ ] Window chrome / fixed 520 width / foreground order.
- [ ] Keyboard Up/Down/Enter/Escape and focus request (builder has these;
  verify disabled selection never gets stuck).
- [ ] Extension command execution and `CommandContext` snapshot.
- [ ] Current palette uses `panel.spacer(rect.size())`, which can reserve the
  whole 520×360 panel and distort the list layout.

### 10.3 Help

- [ ] Rich shortcut rows: monospace accent binding, strong command label,
  muted description, wrapped layout.
- [ ] Mouse & workflow list with monospace accent key names.
- [ ] Scrollable window; current builder help window is a fixed 520×560 rect
  with plain labels.
- [ ] `help.rs` in the current tree only contains `binding_label`; the help
  window itself lives in `shell/region.rs`.

### 10.4 Device browser window

- [ ] See section 7.4. The builder window still exists in
  `shell/region.rs`, but the current `device_editor/browser.rs` only holds
  state and the rich legacy browser is gone.

### 10.5 Render mixdown

- [ ] Format and bit-depth select rows with the legacy labels/descriptions
  (`16-bit PCM`, `24-bit PCM`, `32-bit float`, `OGG Vorbis`).
- [ ] Exact beat `DragValue` fields for start/end; current builder uses
  `0..512` sliders and clamps to 512.
- [ ] Escape closes; close button state.
- [ ] Current builder render window is fixed 480×420 and uses a horizontal
  button row for formats.

### 10.6 DSP Load

- [ ] Resizable/movable 900×450 window with responsive chart height and
  horizontal stat cards. Current builder is a fixed 600×420 rect with a fixed
  560×190 chart and stacked stat labels.
- [ ] Escape closes.
- [ ] Chart grid/border and last-200-bar history (builder paints a simpler
  chart).
- [ ] Realtime repaint behavior while the window is open.

### 10.7 Project picker

- [ ] Loading spinner, scrollable project list, and per-project selection.
- [ ] Current builder list is capped at 8 projects (`projects.iter().take(8)`),
  so longer lists cannot be reached.
- [ ] Window close/cancel behavior; current builder has only a `Cancel` button
  and no title-bar close.
- [ ] Save-as name validation and overwrite confirmation (builder has these;
  verify text edit state and empty-name handling).

### 10.8 Startup splash

- [x] The shell still exposes `show_startup_splash`, and `notwig-app` calls it.
- [ ] Verify the builder shell's startup timing/opacity still hides the
  workspace on entry and fades out; the method is a direct old-builder port,
  not a new implementation.

### 10.9 Recovery window

- [x] New builder recovery window exists (`recovery_window`).
- [ ] Verify keyboard focus/default action, candidate list scrolling for many
  autosaves, and that it blocks interaction with the shell behind it.
- [ ] The dim overlay uses a child at `screen` then `ui.overlay`; verify
  coordinates when the shell root column is offset.

## 11. Application wiring and shortcuts

- [x] `UiIntent` still contains every old variant, and `notwig-app` handles all
  of them (plus recovery variants). Missing UI is mostly missing view
  emissions, not missing command handling.
- [ ] Editor keyboard editing:
  - [ ] audio editor copy/cut/paste/duplicate/delete/select all;
  - [ ] MIDI editor copy/cut/paste/duplicate/delete/select all and arrow-key
    move;
  - [ ] automation editor point editing.
  `handle_shortcuts` deliberately skips editor-focused modes
  (`editor_focused`), and the per-editor `actions.rs` modules are gone.
- [ ] `AppUiState::capture_shortcut` is a stub; shortcut rebinding cannot work.
- [ ] Device drag lifecycle removed from `prepare_frame`:
  `finish_device_drag` is no longer called and `draw_device_drag_preview` is
  not called by the builder shell.
- [ ] Arranger drag state removed from `AppUiState`: `drag`, `time_drag`,
  `track_drag`, `track_drop`, `group_drag`, `bar_selection_drag`,
  `group_preview`, `clip_origins`, `clip_preview`. The builder arranger keeps a
  few mutexes locally but cannot express multi-clip/group/track drags.
- [ ] `track_rows` / `last_track_rows` are no longer populated by the builder
  arranger; `track_at`/`row_rect` consumers (device drop, sidebar, device drag)
  receive empty maps.
- [ ] Clip/device/track context menus are absent from every builder view; all
  corresponding intents exist but are only emitted by `handle_shortcuts` and
  the sidebar where still present.
- [ ] Selection behavior: builder views mostly call simple
  `select_*` intents; verify additive/range selection and primary selection
  for tracks, clips, devices, and time.
- [ ] Double-click behavior:
  - [ ] clip double-click rename/open editor;
  - [ ] lane double-click create clip;
  - [ ] MIDI note double-click delete/create;
  - [ ] track double-click open device editor;
  - [ ] device double-click collapse.
- [ ] Transport:
  - [ ] play/pause, stop, record, loop, metronome are wired in the builder top
  bar;
  - [ ] verify playhead only-while-playing behavior and play-start marker;
  - [ ] verify record-button red active style and tooltip (legacy), current
  builder uses the generic selected icon style.
- [ ] File menu:
  - [ ] Recent Projects submenu;
  - [ ] Download Project on web;
  - [ ] menu icons/hover/escape;
  - [ ] current builder FILE menu is a flat text list.
- [ ] Track/clip editing intents not emitted by any builder view (from old
  view intent inventory): `MoveClips`, `MoveTimeSelection`, `MoveTrack`,
  `MoveDevice`, `SplitClip`, `SetClipRange` (arranger/info/audio/MIDI),
  `SetClipColor`, `SetClipGainCurve`, `PreviewClipGainCurve`,
  `SetClipPanCurve`, `PreviewClipPanCurve`, `SetTrackColor`, `SetTrackInput`,
  `SetTrackMonitorMode`, `SetTrackRecordArm`, `SetAutomationCurve`,
  `OpenPluginWindow`, `RefreshExtensionIndex`, `SetExtensionIndexes`,
  `SetExtensionEnabled`, `InstallExtensionFromIndex`, `ImportExtensionZip`,
  `UninstallExtension`, `InsertAudioClip`, `DownloadProject`,
  `SetClipboard`/`ClipboardError` (editor clipboard paths).
- [ ] `MoveTrack`/`GroupTracks`/`DuplicateTrack` are handled in the app but
  only shell shortcuts emit some of them; verify the arranger exposes the
  corresponding gestures.

## 12. UI toolkit and widget parity

Reference: `plan/EGUI_PARITY.md`, old/new `notwig-ui/src/widgets.rs`,
`ui_builder.rs`, `ui_layout/tree.rs`, `notwig-app/src/ui_renderer/theme.rs`.

### 12.1 Toolkit gaps that affect the app

- [ ] ScrollArea is not implemented as an egui-parity primitive. Many legacy
  panels depend on vertical/horizontal scrolling (info, device list, settings,
  browser, command palette, arranger, MIDI). Current views mostly avoid
  scrolling or use fixed clipping.
- [ ] Grid, menu/menu button, resize handle, frame/group, side/top/bottom/
  central panels, window, area, modal, popup, tooltip are still listed as
  missing in `EGUI_PARITY.md`.
- [ ] Text hint/password/validation, keyboard activation/arrow editing, cursor
  icons, scroll offsets/clipping, focus traversal (Tab/Shift+Tab), and
  accessibility/widget info are listed as missing.
- [ ] Image button, color picker, hyperlink, and toggle switch (custom) are
  still open parity items.
- [ ] Widget state coverage is only partial (inactive/hover/active/focus).

### 12.2 Widgets changed in the current tree (check visual parity)

These were changed in `notwig-ui/src/widgets.rs`; they are not necessarily
wrong, but the old shell was calibrated against the old metrics.

- [ ] Checkbox: box changed from 16×16 to 14×14, row spacing changed to
  `row_centered(2.0, Padding::ZERO)`, checkmark geometry/colour changed, and
  `set_min_size` added. Label font changed 13.0 → 12.5.
- [ ] Toggle switch: track drawing changed to an 8 px rail and handle radius
  changed to `size.y / 2.5`; verify knob vertical centering and hit area.
- [ ] Slider: height changed 18 → 24, rail is 8 px, handle radius changed,
  and the old accent fill bar is gone (only rail + outline handle remain).
  Horizontal/vertical slider geometry and keyboard parity need checking.
- [ ] Checkbox/toggle/slider IDs and hit areas changed; verify all existing
  views still click/drag correctly.
- [ ] Radio, progress bar, spinner, and selectable label are new builder
  primitives. Check their sizing, spacing, animation, and selected colours
  against egui.
- [ ] `label_centered` / `set_min_size` were introduced and are used in the
  shell; verify they do not distort transport buttons or the app bar.
- [ ] Paint helpers (`paint_rect_filled`, `paint_rect_stroke`, `paint_line`,
  `paint_circle`, `paint_rect`) replaced layout helpers
  (`rect_filled`, `rect_stroke`, `line`, `circle`). Confirm the paint helpers
  do not allocate/advance layout and that old views which depended on the
  layout helper semantics are updated.
- [ ] Typography helpers were removed from
  `notwig-ext-core/src/widgets/theme.rs`: `HEADING_SIZE`, `APP_TITLE_SIZE`,
  `heading_font`, `heading`, `page_heading`, and `icon_font`. Current views use
  direct `UiTextStyle` sizes/weights, so section headings and icon glyphs lose
  the old semibold/bold heading treatment and the Lucide-family fallback.
- [ ] `notwig-ext-core/src/widgets/icons.rs` lost `icon_button_sized` and
  `paint`. The old helper provided hover/selected fill, selected border,
  white/accent glyph colour, and tooltip. Current shell has a simpler local
  `icon_button`; legacy views that used `icon_button_sized` have no shared
  equivalent.
- [ ] `notwig-app/src/ui_renderer/theme.rs` changed the renderer palette:
  text 220→228, muted 150→150, panel 30→28, panel_light 45→38, border 80→66,
  accent blue (80,140,255)→orange (255,154,46), button 55→38, disabled
  40→28, plus new `accent_dim`, `button_hover`, `extreme_bg`, `grid`,
  `selection`. Verify every painted widget still uses the intended colour.
- [ ] `notwig-ui/src/ui_builder.rs` now derives its `Theme` from
  `notwig-ui/src/palette.rs`. That changes the old builder colours:
  accent (255,166,66)→(255,154,46), panel (23,24,29)→(28,28,30), panel_light
  (31,33,39)→(38,38,41), lane (27,29,35)→(42,42,45), grid (44,47,56)→
  (66,66,70), text (235,237,242)→(228,228,232), selection (255,210,120)→
  (255,208,122), clip_audio blue (62,142,189)→gold (198,158,66), clip_midi
  (126,170,96)→(104,140,116). Verify this is the intended app palette, not a
  visual regression, especially for arranger clips and shell chrome.
- [ ] The renderer theme now pulls from `notwig_ui::palette`; verify host and
  guest theme snapshots match (extension panel theme snapshot vs renderer
  theme).
- [ ] Font asset setup was refactored into `FONT_SOURCES`/`ui_assets`; verify
  Lucide icon family still resolves and guest text measurement matches host
  shaping.
- [x] Text editing gained persistent cursor/selection, arrow/home/end/delete,
  select-all, copy/cut/paste, and a text-edit scene primitive.
- [ ] Text hint/password/validation and keyboard activation for non-text
  controls remain missing.
- [ ] Overlays/popups can now escape their parent clip rect; verify panels that
  relied on clipping (command palette, device browser, menus) still clip
  correctly.

### 12.3 Shared timeline and form widgets removed

The whole shared timeline widget layer was deleted or reduced, which is why the
legacy editors cannot be ported without rebuilding it:

- [ ] `widgets/draggable_number.rs` deleted. Used by clip start/end/length,
  EQ shift/gain/frequency/Q, and other numeric fields.
- [ ] `widgets/form.rs` deleted. Used by settings select rows, section
  headings, and combo rows.
- [ ] `widgets/timeline/beat_strip/` deleted (`mod.rs`, `loop.rs`,
  `paint.rs`): bar/beat ruler, loop range drag, play-start marker, playhead,
  time-selection markers.
- [ ] `widgets/timeline/clip.rs` deleted: clip colour resolution, clip chrome
  layout, recording-take and payload previews, clip hit geometry.
- [ ] `widgets/timeline/clip_chrome.rs` deleted: clip edge trim handles and
  `ClipChromeDrag`.
- [ ] `widgets/timeline/playhead.rs` deleted: playhead only while playing.
- [ ] `widgets/timeline/selection.rs` deleted: time-selection fill and markers.
- [ ] `widgets/timeline/snap_controls.rs` deleted: grid/snap selector and
  `CONTROLS_WIDTH`.
- [ ] `widgets/timeline/drop_preview.rs` deleted: audio/device drop previews.
- [ ] `widgets/timeline/mod.rs` no longer exports `horizontal_scrollbar`,
  `grid_color`, `draw_playhead`, `snap_controls`, clip types, or timeline
  test API.
- [ ] `widgets/mod.rs` no longer re-exports `format_db`, `format_param`,
  `draggable_number`, `curve_selection`, `draw_stereo_meter`, `knob`,
  `value_drag`, `volume_fader`, or `collapse_handle`.
- [ ] `widgets/timeline/interaction.rs` lost `pointer_delta`,
  `selection_range`, `drag_start_pos`, `drag_current_pos`, `navigation_update`,
  `timeline_navigation`, and `timeline_navigation_unbounded`. Current only has
  `snapped_start`, `snapped_shift`, and `trim_range`.
- [ ] `TimelineGrid` still exists (`widgets/timeline_grid.rs`) and is used by
  the builder regions, but the rest of the timeline toolkit is gone.

### 12.4 Tests and coverage

- [ ] These old integration tests no longer exist in the current tree:
  `arranger.rs`, `arranger_clip_handles.rs`, `arranger_layout.rs`,
  `audio_editor.rs`, `automation.rs`, `clip_chrome.rs`, `clip_trim.rs`,
  `device_browser.rs`, `extension_panel.rs`, `extension_points.rs`,
  `extension_settings.rs`, `grid_controls.rs`, `info_layout.rs`,
  `midi_editor.rs`, `project_picker.rs`, `settings_layout.rs`, `shell.rs`,
  `timeline.rs`, `track_info.rs`, and `widgets.rs`.
- [ ] Current tests remaining in `notwig-ext-core/tests`: `app_extension`,
  `brand`, `drop_target`, `edit`, `fine_drag`, `midi_zoom_stability`,
  `notification_lifecycle`, `selection`, `shell_internal`, `snapping_grid`,
  `splash`, `state`, `waveform`, `waveform_perf_dense`.
- [x] New app tests `ui_parity.rs`, `ui_pixels.rs`, `ui_showcase.rs`,
  `notwig-ui/tests/layout_regressions.rs`, and the expanded
  `notwig-ui/tests/widgets.rs` are committed. They cover primitive widget
  pixels/geometry and text editing, not application-region interactions.
- [ ] No builder regression test covers: info panel interactions, arranger
  track/clip gestures, audio/MIDI keyboard editing, automation editing, device
  cards/EQ/browser, settings pages, panel resizing, or command palette
  scrolling.
- [ ] `notwig-app/tests/workspace.rs` lost the old audio-editor clipboard test
  (`audio_editor_copy_replaces_the_arranger_clipboard`); the corresponding
  builder editor has no replacement coverage.

## 13. Highest-risk concrete defects found during the audit

1. `AppUiState::capture_shortcut` is a no-op, so the Settings → Shortcuts page
   cannot rebind keys.
2. `views/panel_registry.rs` is gone, but the shell still needs the core
   editor-panel selection it used to provide; editor panels are now selected
   by hard-coded booleans and fixed heights.
3. `AppUiState` no longer has the state required for device drag, EQ editing,
   extension settings/index management, group clip drag, or track drag.
4. `prepare_frame` no longer finishes device drags and the shell no longer
   paints the device drag preview.
5. `BuilderMidiEditorRegion` uses `state.ui.state.viewport` for double-click
   note creation while drawing with `editor.viewport`; notes can be created at
   the wrong beat.
6. Builder arranger does not fill `track_rows`; `track_at`/`row_rect` consumers
   cannot find the track under the pointer.
7. Builder arranger always draws the playhead, while the legacy app hid it
   while stopped.
8. Builder command palette truncates the matching command list at 10 entries.
9. Builder project picker truncates the saved-project list at 8 entries.
10. Builder info/device/settings/extensions pages contain text lists and
    checkboxes where the legacy UI had actionable cards, selectors, and
    editors; many corresponding intents are never emitted.

## 14. Consolidated "ported but verify" checklist

These are present in the new tree but should be tested against the old app before
being considered done.

- [ ] Shell region layout: root column wrapper, app-bar padding, status-bar
  separator, centered icon buttons, `set_min_size` calls.
- [ ] Top bar transport buttons, tempo/numerator drag values, denominator
  cycling, CPU button, position readouts.
- [ ] FILE menu flat list, settings/render entries, Escape close.
- [ ] Status bar info/device/clip toggles and hide/show device action.
- [ ] Command palette focus, Up/Down/Enter/Escape, disabled commands, extension
  command execution.
- [ ] Splash fade-in/out and workspace hiding.
- [ ] Recovery window candidate selection, recover/discard, dim overlay.
- [ ] Info panel track rename/active/volume/pan/mute/solo/comment/device list.
- [ ] Info panel clip rename/mute/gain/duplicate/delete.
- [ ] Info panel device bypass/active.
- [ ] Arranger clip move, end resize, time selection, double-click create,
  track add, M/S toggles.
- [ ] Arranger playhead always-on behavior.
- [ ] Audio editor sub-editor tabs, slice move/trim, range selection, gain
  polyline, extension leaf.
- [ ] Audio editor slice-width math and wave/header coordinates.
- [ ] MIDI editor note move/resize-end/create/delete, marquee, velocity lane,
  PreviewNote on click.
- [ ] MIDI editor viewport used by double-click creation and pitch-scroll
  initialization.
- [ ] Device editor selected device header, chain buttons, up-to-8 parameter
  sliders, fake EQ, guest leaf.
- [ ] Device editor parameter IDs/ranges and chain selection.
- [ ] Settings audio page driver/device/rate buttons, block-size sliders,
  Apply/Revert, error/warning.
- [ ] Extension bottom-panel guest leaf focus and input forwarding.
- [ ] Widgets: checkbox 14 px layout, slider 24 px rail/no fill, toggle switch,
  radio/progress/spinner/selectable.
- [ ] Text edit cursor/selection/copy/paste and focus persistence.
- [ ] Theme palette changes for builder and renderer.
- [ ] Overlay/popup clip-rect escape behavior.
- [ ] New pixel/parity tests cover only primitives, not full regions.

## Audit trail

This document was committed incrementally against the old tree at
`591cabe`:

- `36b58fc` — shell parity regressions.
- `da0dfe5` — sidebar, arranger, and audio editor.
- `ab81fb4` — MIDI, automation, and device editor.
- `f5cbb35` — settings, bottom panels, shell windows, app wiring, toolkit.
- `f71f2ca` — repository-wide coverage and latest toolkit changes.
- `f7abfc1` — removed shared timeline/form widgets.
- `17e6910` — automation discovery, typography, and icon helpers.
- `073ee59` — status summary and audit trail.
- `b5c2917` — consolidated ported-but-verify checklist.
- `86b346f`, `c9c4659`, `a27ae09` — final status, count, and scope edits.

Later docs-only edits to this file are not listed individually.

No file from `/home/dev/Coding/notwig-old` is tracked in this repository; the
clone lives outside the working tree as requested.
