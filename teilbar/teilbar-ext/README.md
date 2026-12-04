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
    Cx, ExtensionError, ExtensionPackBuilder, ExtensionPoint,
    teilbar_ext_pack, teilbar_ext_trait,
};

pub const EP_GREETER: ExtensionPoint<dyn GreeterDispatch> =
    ExtensionPoint::typed_single("com.example.greeter");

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
pub fn pack(builder: &mut ExtensionPackBuilder) {
    builder.define(EP_GREETER);
    builder.add(EP_GREETER, || MyGreeter);
}
```

The crate re-exports `bitcode`, `postcard`, and `serde` so generated code and
wire types resolve without extra imports.

## In-process runtime

`Extension` can be used by a host as the in-process runtime. Wrap it with
`into_shared`, register implementations, and create a root context:

```rust
let extension = Extension::new().into_shared();
let cx = extension.root_cx(std::sync::Arc::new(LocalHostCalls), 1);
```

`Cx::extension` and `Cx::extensions` resolve local targets from the runtime.
Local calls dispatch directly through the stored typed instances; only calls
that do not resolve locally fall back to `HostCalls` and the extension host.

`register_extension` generates a unique implementation id from the type name
and a runtime counter, so the same type can be registered more than once.
`register_extension_with_id` accepts an explicit stable id and rejects
duplicates.

## ABI

The wire ABI is `0`. Generated exports use the `teilbar_*` prefix. There is no
backward-compatibility guarantee yet.

## License

MIT OR Apache-2.0.
