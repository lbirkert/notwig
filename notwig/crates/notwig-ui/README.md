# notwig-ui

Pure `egui` drawing toolkit.

## Purpose

`notwig-ui` provides reusable drawing primitives: the shared palette, drag
helpers, the no-paint layout core, the `UiBuilder` immediate-mode layout/input
model, and the shared editor drawing helpers (timeline grid, filled areas, line
editor, extension UI) and egui controls. It depends only on `notwig-core` and
`teilbar-ui`, and owns no application state or extension contracts.

## Owns

- The shared color palette.
- Coarse/fine drag accumulation helpers.
- The no-paint layout tree, measure/place, and scene types (`ui_layout`).
- `UiBuilder` with the frame input snapshot, immediate-mode responses, and the
  frame action list.
- Shared drawing helpers: `timeline_grid`, `area`, `line_editor`, `extension_ui`.
- Reusable egui controls in `components/`.

## Does not own

- Domain state, musical-time types, or curves (see `notwig-ext-api`).
- The application shell, views, intents, or runtime projections (see `notwig-ext-core`).
- Extension contracts or `AppExtension` (see `notwig-ext-api`).

## Module map

| Module | Contents |
|---|---|
| `palette.rs` | Shared color constants |
| `fine_drag.rs` | Shared coarse/fine drag offsets |
| `ui_builder.rs` | Immediate-mode builder, frame input, responses, and actions |
| `ui_layout/` | No-paint layout tree, measure/place, and scenes |
| `timeline_grid.rs` | Timeline grid geometry, painting, and snap-bypass rules |
| `area.rs` | Filled polyline/curve area meshes |
| `line_editor.rs` | Shared time/value line editor |
| `extension_ui.rs` | Shared extension editor composition |
| `components/` | Reusable egui controls and meters |
