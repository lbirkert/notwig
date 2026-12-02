# notwig-ui-layout

No-paint, egui-compatible UI layout core.

## Purpose

Owns the serializable visual tree, egui-compatible cursor/measure/place logic,
and placed scenes used by guest UI builders and the host painter. Text
measurement and painting are supplied by callers; this crate has no egui painter,
extension, project, or host dependency.

## Module map

- `layout.rs`: ported egui layout, region, alignment, and frame sizing.
- `placer.rs`: ported stateful layout cursor.
- `tree.rs`: `UiNode`, `PlacedNode`, `Scene`, text/color/font wire types, and
  `TextMeasurer`.
- `lib.rs`: `LayoutUi`, spacing, and re-exports.

## Boundaries

- No fonts, theme bytes, galleys, meshes, or textures.
- No `egui::Ui`, painter, or host state.
- No extension traits or application state.
