# Everything is an Extension

`teilbar-example` is a small application built on Teilbar's core idea: there is
no privileged application object. The whole application is a set of extension
implementations composed through points.

## Points

The example defines these points:

| Point | Cardinality | Purpose |
| --- | --- | --- |
| `demo.app` | single | Root application shell |
| `demo.header` | single | Top bar |
| `demo.sidebar` | single | Left navigation |
| `demo.content` | single | Main content |
| `demo.status` | many | Status contributions |
| `demo.command` | many | Command palette entries |

None of these are built into Teilbar. They live in the example's contract
crate, exactly like a third-party host would define them.

## Root

The root implementation composes the app:

```rust
#[teilbar_ext_impl(App)]
impl ExampleApp {
    async fn draw(&self, cx: &Cx, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        let mut column = ui.column(0.0, Padding::ZERO);

        let header = column.child();
        let header = cx.extension(EP_HEADER).draw(header).await?;
        column.add(header);

        let mut row = column.row(0.0, Padding::ZERO);
        let sidebar = row.child();
        let sidebar = cx.extension(EP_SIDEBAR).draw(sidebar).await?;
        row.add(sidebar);

        let content = row.child();
        let content = cx.extension(EP_CONTENT).draw(content).await?;
        row.add(content);

        column.add(row);
        ui.add(column);
        Ok(ui)
    }
}
```

The shell does not know what the header, sidebar, or content do. It only knows
the point ids and the draw contract.

## Implementations

Each region is its own implementation:

- `HeaderExtension` draws a title and transport-like controls.
- `SidebarExtension` draws navigation buttons and emits a selected page.
- `ContentExtension` draws the selected page.
- `StatusExtension` contributes a footer item.
- `CommandExtension` contributes a command entry.

They can be registered in-process or loaded from packages. Teilbar treats both
the same way.

## Why this matters

The example is a host, not a Teilbar feature. It proves that:

- a host can define its own points without forking Teilbar;
- the shell can be an extension;
- composition is just typed calls over `UiBuilder`;
- packages can contribute regions and commands without special cases.

Run it from the nested Teilbar workspace:

```sh
cd crates/teilbar
cargo run -p teilbar-example
```

Or from the repository root:

```sh
cargo run --manifest-path crates/teilbar/Cargo.toml -p teilbar-example
```
