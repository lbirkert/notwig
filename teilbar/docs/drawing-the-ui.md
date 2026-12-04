# Drawing the UI

Extensions do not get the host's `egui::Context`. They get a `UiBuilder`: an
owned description of widgets and containers. The host places these descriptions
and paints the result.

That separation is what makes composition safe. An extension can change its own
tree, but it cannot paint over someone else's.

## Building a tree

`UiBuilder` methods mutate the builder in place, so return it at the end:

```rust
impl Header for MyHeader {
    async fn draw(&self, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        ui.label("Teilbar");
        ui.label("Everything is an extension");
        Ok(ui)
    }
}
```

Containers are builders too. `child()` creates an empty builder, `add()` places
a finished child into its parent:

```rust
let mut column = ui.column(8.0, Padding::same(12.0));
column.label("First");
column.label("Second");
ui.add(column);
```

For nested composition, the `ui_scope!` macro keeps the same variable name at
every level:

```rust
ui_scope!(ui.row(8.0, Padding::ZERO), {
    ui.label("Left");
    ui.label("Right");

    ui_scope!(ui.column(4.0, Padding::ZERO), {
        ui.label("Nested");
    });
});
```

If the block exits early, the partial child is dropped instead of being added.
`.await`, `?`, and `return` inside the block behave normally.

## Styling

A `SurfaceStyle` describes padding, gap, colors, and an optional minimum size.
Use `styled_column` and `styled_row` to apply one:

```rust
let style = SurfaceStyle {
    padding: Padding::same(12.0),
    gap: 8.0,
    ..SurfaceStyle::default()
};
let mut boxed = ui.styled_column(style);
boxed.label("Styled content");
ui.add(boxed);
```

Styles are values, not global state. An extension cannot change another
extension's style.

## Combining extension output

The root extension usually builds a layout and asks other points for their
trees:

```rust
let header = cx.extension(EP_HEADER).draw(ui.child()).await?;
ui.add(header);

for status in cx.extensions(EP_STATUS)? {
    ui.label(status.text().await?);
}
```

`UiHost`, in the `teilbar-ui` crate, turns the final builder into a frame the
host can paint with egui. You only need it once, in your window code.
