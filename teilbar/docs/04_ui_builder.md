# UiBuilder

`UiBuilder` is Teilbar's host-owned UI composition model. It is an immediate-mode
tree of layout, input, and paint data. It never carries host pointers, font
bytes, galleys, meshes, or textures.

## Root

The host creates a `UiHost` and a root builder:

```rust
let mut host_ui = teilbar_ui::UiHost::new(egui_context.clone());
host_ui.show(&egui_context, rect, |mut ui| {
    ui_scope!(ui.column(8.0, Padding::same(12.0)), {
        ui.label("Hello");
        let child = ui.child();
        let child = draw_child(child);
        ui.add(child);
    });
    ui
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
ui_scope!(ui.column(8.0, Padding::same(12.0)), {
    ui.label("Hello");
    ui.button("Press");
});
```

`ui_scope!` creates the child container, rebinds `ui` to it for the block, and
adds it to the parent afterwards. The first argument must be a method call on
the builder binding, for example `ui.column(...)`, `ui.row(...)`, or
`ui.styled_column(...)`. Nesting works because each scope shadows `ui`.

The block is expanded inline, so `.await`, `?`, and early returns behave as
they do in the surrounding function. If the block exits early, the partial
child is dropped instead of being added.

Extension calls move the builder across a contract boundary, so they keep the
explicit owned-child form:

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

## Styling

Teilbar has no fixed application style. An app owns its visual language and
passes it down through `SurfaceStyle` values:

```rust
let theme = Theme::default();
let card_style = SurfaceStyle::panel(theme)
    .with_padding(Padding::same(12.0))
    .with_gap(6.0)
    .with_min_size(egui::vec2(220.0, 0.0));

ui_scope!(ui.styled_column(card_style), {
    ui.label_with_style("Header", SurfaceStyle::heading(theme));
    ui.label("The surface paints the bounds behind this content.");
});
```

`SurfaceStyle` groups fill, stroke, corner radius, padding, gap, and minimum
size. `styled_column`, `styled_row`, and `styled_stack` apply it to a child
builder; `set_surface` applies it to any existing builder. The surface paints
behind the builder's content and covers its final size, including padding.

The example keeps its app-owned style in `teilbar-example/src/style.rs`, which
shows the intended pattern: Teilbar provides the primitives, the application
owns the visual system.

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
