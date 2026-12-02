# notwig-ui

Pure `egui` drawing toolkit.

## Purpose

`notwig-ui` provides reusable, domain-agnostic drawing primitives: controls,
the shared palette, drag helpers, the no-paint layout core, and the `UiBuilder`
immediate-mode layout/input model. It has no workspace dependencies and knows
nothing about Notwig domain types or extension contracts.

Core extension views live in `notwig-ext-core`; extension-facing musical-time and
curve widgets live in `notwig-ext-api`.

## Owns

- Generic egui controls: labels, sections, toggles, dropdowns, knobs, value
  drags, stereo meters, and volume faders.
- The shared color palette.
- Coarse/fine drag accumulation helpers.
- The no-paint layout tree, measure/place, and scene types (`ui_layout`).
- `UiBuilder` with the frame input snapshot, immediate-mode responses, and the
  frame action list.

## Does not own

- Domain state, musical-time types, or curves (see `notwig-ext-api`).
- The application shell, views, intents, or runtime projections (see `notwig-ext-core`).
- Extension contracts or `AppExtension` (see `notwig-ext-api`).

## Module map

| Module | Contents |
|---|---|
| `components/` | Extension-neutral egui controls, meters, and value drags |
| `palette.rs` | Shared color constants |
| `fine_drag.rs` | Shared coarse/fine drag offsets |
| `ui_builder.rs` | Immediate-mode builder, frame input, responses, and actions |
| `ui_layout/` | No-paint layout tree, measure/place, and scenes |
