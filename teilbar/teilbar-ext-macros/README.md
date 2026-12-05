# teilbar-ext-macros

Procedural macros for Teilbar extension packs.

## Attributes

| Attribute | Purpose |
| --- | --- |
| `#[teilbar_ext_pack]` | Declare one pack and generate all three ABI phases |
| `#[teilbar_ext_trait]` | Generate wire types, RPC handle, and dispatch glue |
| `#[teilbar_ext_point]` | Declare a point as a unit struct that implements `ExtensionPoint` |

A pack function receives an `ExtensionPackBuilder`. Put `define` and
`replace` first, then `add` and `on_unload`. `replace` clears every other
registration on the point and installs this pack's additions. Points used
without `define` are recorded as dependencies and validated by the host after
all packs have been fetched.

Implementations write `impl Trait for Type` directly; the trait attribute
generates the local wrapper and dispatch glue, so registration takes the
implementation value unchanged. A point is a unit struct declared with
`#[teilbar_ext_point(Trait, "id", count = 1..)]` and is passed by value.

Authors normally use the re-exports from `teilbar-ext` rather than depending on
this crate directly.

## Generated ABI

The load macro emits the `teilbar_*` exports for the target platform. It does
not emit device, command, or panel exports; those are host-defined surfaces in
Teilbar.

## License

MIT OR Apache-2.0.
