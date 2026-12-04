# teilbar-ext-macros

Procedural macros for Teilbar extension packs.

## Attributes

| Attribute | Purpose |
| --- | --- |
| `#[teilbar_ext_pack]` | Declare one pack and generate all three ABI phases |
| `#[teilbar_ext_trait]` | Generate wire types, RPC handle, and an object-safe dispatch trait |

A pack function receives an `ExtensionPackBuilder` and calls `define(EP)`,
`define(EP)` and `replace(EP)` first, then `add(EP, factory)` and
`on_unload(callback)`. `replace` clears
every other registration on the point and installs this pack's additions,
which may be several `add` calls with different implementation types. With no
`add` on the point, `replace` leaves it empty and `extensions` returns no
targets. Points used without `define` are recorded as dependencies and are
validated by the host after all packs have been fetched.

Implementations write `impl Trait for Type` directly; the trait attribute
generates the local wrapper and dispatch glue, so registration takes the
implementation value unchanged. Extension points are typed by the generated
`TraitDispatch` trait object.

Authors normally use the re-exports from `teilbar-ext` rather than depending on
this crate directly.

## Generated ABI

The load macro emits the `teilbar_*` exports for the target platform. It does
not emit device, command, or panel exports; those are host-defined surfaces in
Teilbar.

## License

MIT OR Apache-2.0.
