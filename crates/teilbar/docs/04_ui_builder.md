# UiBuilder

`UiBuilder` is Teilbar's host-owned UI composition model. It is an immediate-mode
tree of layout, input, and paint data. It never carries host pointers, font
bytes, galleys, meshes, or textures.

## Root

The host creates a `UiHost` and a root builder:

```rust
let mut host_ui = teilbar_ui::UiHost::new(egui_context.clone());
host_ui.show(&egui_context, rect, |root| {
    let mut column = root.column(8.0, Padding::same(12.0));
    column.label("Hello");
    let child = column.child();
    let child = draw_child(child);
    column.add(child);
    root.add(column);
});
```

`UiHost` owns:

- the frame input snapshot (`UiInput`);
- active id and focus;
- scroll offsets;
- text edit state (cursor, anchor);
- action draining;
- painting.

The host supplies a `UiInput` snapshot. An egui adapter can build it from
`egui::Context`, but the headless path only needs the snapshot.

## Children

```rust
let child = ui.child();
let child = extension.draw(child).await?;
ui.add(child);
```

- `child()` snapshots a constrained frame at the parent cursor.
- `add()` merges child nodes and advances the parent by the child's size.
- A child can expand the parent's min/max rect.
- A child cannot mutate the parent's existing siblings or cursor.
- A child error discards only the child builder.

## Widgets

`teilbar-ui` owns the generic egui widget set: labels, buttons, checkboxes,
radios, sliders, drag values, text edits, dropdowns, scroll areas, tooltips,
menus, popups, windows, modals, progress bars, separators, spinners, areas,
panels, grids, and resize handles.

The parity target is egui itself. Widget coverage is incremental; the parity
matrix and pixel tests live with the crate.

## Guest egui panels

Complex custom painting can remain a guest-egui leaf:

1. The builder reserves a rectangle.
2. Teilbar supplies the guest a private `egui::Context`.
3. The guest draws and returns a `PanelFrame`.
4. Teilbar validates meshes, textures, actions, and limits.
5. The host composites the frame into the reserved rectangle.

The host never receives guest textures under a shared id; Teilbar remaps texture
ids into a per-panel namespace.

## Assets

The host sends `UiAssets` once per extension:

- font bytes and families;
- theme snapshot;
- `pixels_per_point`;
- asset version.

The guest measures text with the supplied fonts. The host re-shapes text when
painting the returned scene. Glyph geometry is never serialized.
