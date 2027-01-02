# teilbar-ext-macros

Procedural macros for Teilbar extension packs.

## Attributes

| Attribute | Purpose |
| --- | --- |
| `#[teilbar_ext_pack]` | Declare one pack and its build function |
| `#[teilbar_ext_point]` | Declare a fixed point as a unit struct that implements `ExtensionPoint` |
| `#[teilbar_ext_key]` | Declare an extension key as a unit struct (fixed) or tuple struct wrapping `&str` (open-ended) |

Ordinary Rust traits are extension traits; no trait attribute is required.

A pack function receives an `ExtensionPackBuilder`. Put `define` and
`replace` first, then `add` and `on_unload`. `replace` clears every other
registration on the point and installs this pack's additions. Points used
without `define` are recorded as dependencies and validated by the host after
all packs have been fetched.

Implementations write `impl Trait for Type` directly and registration takes an
`Arc<dyn Trait>` / `Arc<Impl>`. A point is a unit struct declared with
`#[teilbar_ext_point(PACK, Trait, count = 1..)]`; a key is declared with
`#[teilbar_ext_key(Trait)]` either as `struct FixedKey;` or
`struct FamilyKey<'a>(&'a str);`.

Authors normally use the re-exports from `teilbar-ext` rather than depending on
this crate directly.

## Runtime

Teilbar extensions are in-process direct trait calls. Packs no longer emit
wasm/native ABI exports; devices, commands, and panels remain host-defined
surfaces.

## License

MIT OR Apache-2.0.
