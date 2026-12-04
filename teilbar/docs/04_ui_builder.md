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

## Layout containers

The egui layout scopes are builder constructors used with `ui_scope!`:

```rust
ui_scope!(ui.horizontal_wrapped(6.0, Padding::ZERO), {
    ui.label("one");
    ui.label("two");
});

ui_scope!(ui.columns(2, 12.0), {
    ui.label("left");
    ui.label("right");
});
```

Available constructors include `column`, `row`, `vertical`, `horizontal`,
`horizontal_centered`, `horizontal_wrapped`, `right_to_left`, `bottom_up`,
`vertical_centered`, `vertical_centered_justified`, `centered`, `indent`,
`grid`, `columns`, `columns_const`, `stack`, and `group`.

Sizing helpers such as `set_width`, `set_height`, `set_min_width`,
`set_max_width`, `set_width_range`, `shrink_width_to_current`, and
`expand_to_include_rect` apply to the current builder.

## Widgets

`teilbar-ui` owns the generic egui widget set: labels, buttons, checkboxes,
radios, sliders, drag values, text edits, dropdowns, scroll areas, tooltips,
menus, popups, windows, modals, progress bars, separators, spinners, areas,
panels, grids, and resize handles.

Widgets are `UiBuilder` methods. The closure-based egui layout scopes use
`ui_scope!` instead. See [`07_ui_parity.md`](07_ui_parity.md) for the full
mapping and the egui APIs that remain host-owned.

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

`UiStyle` is the inherited widget style. It stores the real `egui::Style` in
`UiStyle::egui_style`, so egui’s default dark theme, light theme, spacing,
text styles, and widget visuals apply directly:

```rust
let mut style = ui.style().clone();
style.enabled = false;
ui.set_style(style);

let mut egui_style = egui::Style::default();
egui_style.visuals = egui::Visuals::light();
ui.set_egui_style(egui_style);
```

Children clone their parent’s style. `Theme` remains the app-owned palette for
`SurfaceStyle`; widgets read `egui_style`.

## Interaction

`Response` exposes egui-style verbs:

```rust
let response = ui.button("Save");
if response.clicked() {
    // primary click
}
if response.clicked_by(PointerButton::Secondary) {
    // context click
}
if response.changed() {
    // value widget changed
}
```

`UiInput` carries per-button press/release/double-click state, and `Sense`
selects hover, click, drag, or focus behavior for allocated rectangles.

## Painting

Non-layout drawing is available directly and through `UiPainter`:

```rust
ui.paint_rect_filled(rect, color, 6.0);
ui.line_segment([a, b], (color, 1.0));
ui.text(pos, Align2::LEFT_TOP, "label", style);

let mut painter = ui.painter_at(rect);
painter.circle_filled(center, radius, color);
```

These primitives never advance the layout cursor. Layout space comes from
`spacer`, `interact`, `allocate_*`, or a widget.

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
