# teilbar-ext

Author SDK for in-process Teilbar extensions.

## Purpose

`teilbar-ext` defines extension traits, points and keys, direct trait-reference
catalogs, lifecycle pack builders, manifests, shared state, and the extension
context. It defines no built-in points; a host supplies its own contracts.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `macros` | yes | Re-export `teilbar-ext-macros` |

## Example

```rust
use std::sync::Arc;
use teilbar_ext::{
    ExtensionContext, ExtensionError, ExtensionPack, ExtensionPackConfig,
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "com.example.greeter",
    name: "Greeter",
    author: "Example",
};

#[teilbar_ext_trait]
pub trait Greeter {
    fn greet(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError>;
}

#[teilbar_ext_point(PACK, Greeter, count = 1)]
pub struct GreeterPoint;

pub struct MyGreeter;
impl Greeter for MyGreeter {
    fn greet(&self, cx: &ExtensionContext, name: String) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok(format!("Hello, {name}!"))
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.defines(GreeterPoint);
    pack.adds(GreeterPoint, || Arc::new(MyGreeter));
}
```

Trait methods are synchronous and take `&self`. The context, when present, is
passed explicitly at the call site.

## Calling extensions

`cx.extension(Point)` returns a borrow guard that dereferences to the trait
implementation. `cx.extensions(Key(""))` returns all implementations of one key
family; iterate it with `.iter()`. `cx.state::<T>()` returns mutable access to
host-owned shared state declared with `pack.defines_state::<T>()`.

## Extension keys

Legacy points define a fixed slot and cardinality. Extension keys identify one
implementation by a stable string, so the same interface can expose any number
of independently addressable extensions:

```rust
use std::sync::Arc;
use teilbar_ext::teilbar_ext_key;

#[teilbar_ext_key(Greeter)]
pub struct GreeterKey<'a>(&'a str);

pack.adds(GreeterKey("greet.formal"), || Arc::new(FormalGreeter));
```

Resolve one implementation with `cx.extension(GreeterKey("greet.formal"))`.
`cx.extensions(GreeterKey(""))` returns every registered implementation for the
interface, ordered by key hash. Registering the same key twice is rejected.

## In-process runtime

`Extension` can be used by a host as a standalone catalog owner. The `teilbar`
crate wraps one or more extension packs into a `Runtime` and exposes
`Runtime::context()`.

## License

MIT OR Apache-2.0.
