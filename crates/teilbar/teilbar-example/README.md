# teilbar-example

An example application built with Teilbar's core idea: **everything is an
extension**.

## Run

```sh
cargo run -p teilbar-example
```

## Structure

The example defines its own points:

| Point | Cardinality | Purpose |
| --- | --- | --- |
| `demo.app` | single | Root shell |
| `demo.header` | single | Top bar |
| `demo.sidebar` | single | Left navigation |
| `demo.content` | single | Main content |
| `demo.status` | many | Footer contributions |

None of these are built into Teilbar. `contract.rs` defines the points and
traits; each region is an implementation; `DemoApp` composes them through the
registry and `UiBuilder`.

## Why this matters

- The shell is an extension.
- The header, sidebar, content, and status line are extensions.
- Teilbar only loads, routes, and paints; it has no privileged application
  object.

## License

MIT OR Apache-2.0.
