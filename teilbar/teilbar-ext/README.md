# teilbar-ext

Author SDK and shared wire protocol for Teilbar extensions.

## Purpose

`teilbar-ext` defines extension points, typed interface traits, the guest
runtime, lifecycle builders, manifests, target matching, and the ABI helpers.
It defines no built-in points; a host supplies its own contracts.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `macros` | yes | Re-export `teilbar-ext-macros` |
| `ui` | yes | Re-export `teilbar-ui` builder/input/action/assets |
| `panel` | yes | Re-export guest-egui panel frame types |
| `full` | no | All of the above |

Use `default-features = false` for data-only guests or for the packing CLI.

## Example

```rust
use teilbar_ext::{
    Cx, ExtensionError, ExtensionPackBuilder,
    teilbar_ext_pack, teilbar_ext_point, teilbar_ext_trait,
};

#[teilbar_ext_point(Greeter, "com.example.greeter", count = 1)]
pub struct GreeterPoint;

#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError>;
}

pub struct MyGreeter;
impl Greeter for MyGreeter {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError> {
        let _ = cx;
        Ok(format!("Hello, {name}!"))
    }
}

#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(GreeterPoint);
    pack.add(GreeterPoint, || MyGreeter);
}
```

The crate re-exports `bitcode`, `postcard`, and `serde` so generated code and
wire types resolve without extra imports.

## Extension keys

Legacy points define a fixed slot and cardinality. Extension keys identify one
implementation by a stable string, so the same interface can expose any number
of independently addressable extensions:

```rust
use teilbar_ext::teilbar_ext_key;

#[teilbar_ext_key(Greeter)]
pub struct GreeterKey<'a>(&'a str);
```

Register with `pack.adds(GreeterKey("greet.formal"), || FormalGreeter)` and
resolve one implementation with `cx.extension(GreeterKey("greet.formal"))`.
`cx.extensions::<GreeterKey<'_>>()` returns every registered key for the
interface, ordered by the key hash. Keys are stored by their hashed target id;
registering the same key twice is rejected. Bulk `cx.extensions_of(Point)` and
single `cx.extension(Point)` keep working for legacy points.

## In-process runtime

`Extension` can be used by a host as the in-process runtime. Wrap it with
`into_shared`, register implementations, and create a root context:

```rust
let extension = Extension::new().into_shared();
let cx = extension.root_cx(std::sync::Arc::new(LocalHostCalls), 1);
```

`Cx::extension`, `Cx::extensions`, and `Cx::extensions_of` resolve local targets
from the runtime. Local calls dispatch directly through the stored typed
instances; only calls that do not resolve locally fall back to `HostCalls` and
the extension host.

`register_extension` generates a unique implementation id from the type name
and a runtime counter, so the same type can be registered more than once.
`register_extension_with_id` accepts an explicit stable id and rejects
duplicates.

## ABI

The wire ABI is `0`. Generated exports use the `teilbar_*` prefix. There is no
backward-compatibility guarantee yet.

## License

MIT OR Apache-2.0.
