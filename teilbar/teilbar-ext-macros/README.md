# teilbar-ext-macros

Procedural macros for Teilbar extension packages.

## Attributes

| Attribute | Purpose |
| --- | --- |
| `#[teilbar_ext(preload)]` | Declare extension points before load |
| `#[teilbar_ext(load)]` | Register implementations and generate the main guest ABI |
| `#[teilbar_ext(unload)]` | Release package-owned resources |
| `#[teilbar_ext_trait]` | Generate typed request/response/dispatcher/handle code |
| `#[teilbar_ext_impl(Trait)]` | Generate typed dispatch for an inherent impl block |

Authors normally use the re-exports from `teilbar-ext` rather than depending on
this crate directly.

## Generated ABI

The load macro emits the `teilbar_*` exports for the target platform. It does
not emit device, command, or panel exports; those are host-defined surfaces in
Teilbar.

## License

MIT OR Apache-2.0.
