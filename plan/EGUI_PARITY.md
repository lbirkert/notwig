# egui parity for UiBuilder

Goal: every egui widget/container primitive has a `UiBuilder` equivalent with
the same layout, interaction, and visual behavior. Prefer calling egui's own
widget/style code when a host-side adapter is possible; otherwise mirror the
egui 0.32 source exactly.

The showcase must render each supported primitive side by side with egui, and
parity tests must compare geometry and, where possible, painted output.

## Primitive status

### Text and drawing
- [x] label / styled label
- [x] separator
- [x] spacer
- [x] filled/stroked rect, line, circle, polygon, image/texture primitives
- [x] explicit hyperlink

### Buttons and selection
- [x] button
- [x] selectable button / selectable label
- [x] checkbox
- [x] radio button
- [ ] toggle switch (not an egui primitive; keep custom)
- [x] image button
- [x] color picker (RGBA sliders)

### Values and progress
- [x] horizontal slider (geometry mirrored; keyboard parity pending)
- [x] drag value
- [x] progress bar
- [x] spinner
- [x] vertical slider

### Text input
- [x] single-line text edit (basic)
- [x] multiline text edit (basic)
- [x] selection, cursor movement, copy/paste
- [x] password mode / text hint
- [x] combo box / dropdown (basic)
- [x] text hint (validation pending)

### Containers and layout
- [x] column, row, stack
- [x] fixed-size child and explicit-rect child
- [x] scroll area (vertical, no gesture hover hiding)
- [x] grid (uniform columns, left/center cells)
- [x] collapsing header (basic)
- [x] menu button / menu (basic)
- [x] resize handle
- [x] frame/group (group)
- [ ] side panel / top panel / bottom panel
- [ ] central panel
- [x] window (title bar, separator, drag)
- [ ] area
- [x] modal (dim + window)
- [x] popup (anchored panel)
- [x] tooltip (framed hover label)

### Interaction parity
- [x] hover state
- [x] press/release/click capture
- [x] pointer drag capture
- [x] keyboard focus persistence
- [x] keyboard activation and arrow-key editing for buttons/checkboxes/sliders
- [x] cursor icons (buttons, text edits, sliders, handles)
- [ ] scroll offsets
- [ ] clipping/scroll behavior
- [x] focus traversal (Tab/Shift+Tab)
- [ ] accessibility/widget info parity

### Rendering parity
- [x] shared host font assets for measurement and paint
- [x] egui theme colors for buttons/inputs
- [x] pixel-comparison harness against egui (software rasterizer)
- [ ] parity coverage for every widget state (inactive/hover/active/focus)

## Work order

1. Value widgets: radio button, progress bar, spinner, selectable label.
2. Text input parity: text edit selection/cursor, combo box.
3. Containers: scroll area, collapsing header, frame, menu.
4. Window/popup/modal/panel parity.
5. Automated parity tests for layout and painted shapes; pixel comparison
   harness for the showcase.

## Task order

1. Continue egui primitive parity until the checklist is complete.
2. Keep the per-widget pixel harness and showcase screenshot guard green.
3. LAST: when finished porting egui, port the previous existing app features
   from [`BROKEN_APP.md`](BROKEN_APP.md) until feature parity.
