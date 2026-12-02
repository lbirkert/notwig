# notwig-renderer

Egui paint adapter for the no-paint UI layout core.

## Purpose

Paints `notwig-ui-layout::Scene` with the host `egui::Painter`, supplies host
text metrics through `TextMeasurer`, and owns the core-widget theme. Layout,
measurement, and scene construction live in `notwig-ui-layout`, not here.

The crate has no extension, project, audio, runtime, or input state.

## Boundaries

- No `egui::Ui` layout or widget system.
- `egui` is used for font shaping and painting primitives.
- No extension traits or wire types.
- No scene construction; it consumes a placed scene.

## Module map

- `renderer.rs`: `Renderer`, host text measurement, scene paint, text shaping.
- `theme.rs`: default colors for core widgets.
- `lib.rs`: re-exports.

## Testing

Tests verify egui layout parity through `notwig-ui-layout`, host text metrics,
scene painting, guest-leaf discovery, and scroll geometry.
