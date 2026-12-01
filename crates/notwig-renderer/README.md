# notwig-renderer

Egui-backed layout and paint tree for extension UI surfaces.

## Purpose

Owns the host-side visual tree, layout, scene, and egui-backed text measurement
and painting for extension UI surfaces. The layout primitives port egui 0.32's
`Layout`, `Region`, and `Placer` behavior, including cursor movement, wrapping,
alignment, justification, and available-space calculation.

The crate depends on `egui` for font metrics and painting primitives, but the
tree and layout model are independent of `egui::Ui`. It does not depend on
`notwig-ext-api`; `notwig-ui::ui_tree` converts `UiOp` logs into this crate's
`UiNode` tree at the app boundary.

## Provenance

The initial `Layout` and `Placer` implementation is ported from egui 0.32.3.
egui is licensed under MIT OR Apache-2.0; the ported files retain an attribution
header.

## Boundaries

- No project, audio, extension, runtime, or input state.
- No `egui::Ui` layout or widget system; layout is the Notwig tree.
- `egui` is used for text measurement and painting.
- No extension-op types; conversion belongs to `notwig-ui`.
- `LayoutUi` is a measured cursor: allocate a widget and the next position is
  updated immediately.

## Module map

- `layout.rs`: directions, alignment, cursor region, frame sizing, and wrapping.
- `placer.rs`: stateful cursor wrapper.
- `tree.rs`: `UiNode`, measurement, layout, scenes, core widgets, and
  guest-egui leaf discovery.
- `renderer.rs`: host-owned renderer connecting layout to egui fonts/painting.
- `theme.rs`: default colors for core widgets.
- `lib.rs`: `LayoutUi`, spacing, and re-exports.

## Testing

Tests compare behavior against egui where practical and cover horizontal,
vertical, wrapping, justified, fixed-size, scroll, paint, and guest-leaf
layouts.
