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
- [ ] Audio input selector:
  - [ ] named inputs from Audio Settings;
  - [ ] `Stereo` / `Mono` labels;
  - [ ] `No inputs configured in Audio Settings.` empty state;
  - [ ] `Clear input` action;
  - [ ] emits `SetTrackInput`.
- [ ] Monitor mode selector with `Disabled` / `Enabled` / `Low Latency` and the
  low-latency explanatory text. Emits `SetTrackMonitorMode`.
- [ ] Device list rows:
  - [ ] per-device power/bypass icon;
  - [ ] selected state using the current selection group;
  - [ ] additive selection with Command/Shift;
  - [ ] `No devices on this track.` empty state;
  - [ ] chain latency readout (`Chain latency …`).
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
