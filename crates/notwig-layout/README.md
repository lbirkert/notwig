# notwig-layout

Standalone, egui-compatible layout engine.

## Purpose

Owns box layout for extension UI surfaces without depending on `egui`. The
initial implementation ports egui 0.32's `Layout`, `Region`, and `Placer`
behavior, including cursor movement, wrapping, alignment, justification, and
available-space calculation.

## Provenance

The initial `Layout` and `Placer` implementation is ported from egui 0.32.3.
egui is licensed under MIT OR Apache-2.0; the ported files retain an attribution
header.

## Boundaries

- No painting, rendering, input handling, text shaping, or widgets.
- No project, audio, or extension state.
- Geometry types come from `emath`.
- `LayoutUi` is a measured cursor: allocate a widget and the next position is
  updated immediately.

## Module map

- `layout.rs`: directions, alignment, cursor region, frame sizing, and wrapping.
- `placer.rs`: stateful cursor wrapper.
- `lib.rs`: `LayoutUi`, spacing, and allocation helpers.

## Testing

Tests compare behavior against egui where practical and cover horizontal,
vertical, wrapping, justified, and fixed-size layouts.
