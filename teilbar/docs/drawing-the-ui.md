# Drawing the UI

Now for the fun part.

An extension never gets the host's `egui::Context`. I made that choice because handing out the real context means any extension can paint over any other extension, and then layout stops being composable. Instead, an extension gets a `UiBuilder`: an owned description of the widgets and containers it wants.

You can think of it as a small tree the extension fills in and hands back:

```text
extension builds ──▶ [ label, row[button, label], ... ] ──▶ host paints one scene
```

The host places everyone's trees and paints the result. Your extension only ever touches its own tree.

## Building a tree

The builder methods change the builder in place, so remember to return it at the end:

```rust
impl Header for MyHeader {
    async fn draw(&self, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        ui.label("Teilbar");
        ui.label("Everything is an extension");
        Ok(ui)
    }
}
```

Notice that I wrote `mut ui`. Forgetting that is the first mistake everyone makes, including me.

Containers are builders too. You make a child with `column` or `row`, put things in it, then `add` it to its parent:

```rust
let mut column = ui.column(8.0, Padding::same(12.0));
column.label("First");
column.label("Second");
ui.add(column);
```

For deeper nesting, `ui_scope!` keeps the same name at every level. I find this much easier to read than a pyramid of `let mut child = ...`:

```rust
ui_scope!(ui.row(8.0, Padding::ZERO), {
    ui.label("Left");
    ui.label("Right");

    ui_scope!(ui.column(4.0, Padding::ZERO), {
        ui.label("Nested");
    });
});
```

The macro expands inline, so `.await`, `?`, and `return` inside the block behave exactly as you would expect. If the block leaves early, the unfinished child is dropped instead of added.

## Styling

A `SurfaceStyle` is just a value describing padding, gap, colors, and an optional minimum size:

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

There is no global theme an extension can change for everyone else. It styles its own container and that's it. This is a small restriction that buys a lot of predictability.

## Combining output from other points

The shell usually builds a layout and asks other points for their trees:

```rust
let header = cx.extension(EP_HEADER).draw(ui.child()).await?;
ui.add(header);

for status in cx.extensions(EP_STATUS)? {
    ui.label(status.text().await?);
}
```

`ui.child()` gives me an empty builder that inherits the right rectangle and layout. The header fills it, and I place the result. Nothing has to agree on widget ids or coordinate math.

`UiHost` is the only piece that turns the final builder into a frame the window can paint. You set it up once in your window code and forget about it.
