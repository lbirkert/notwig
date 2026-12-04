# Extension model

## Points

An extension point is a typed key:

```rust
pub const EP_EDITOR: ExtensionPoint<dyn Editor> =
    ExtensionPoint::typed_single("demo.editor");
```

A point records:

- a stable id;
- a cardinality (`Many` or `Single`);
- an optional structural trait hash and ABI version for typed points.

Teilbar ships no points. The host defines them in a contract crate. A package
may also define a point during `preload`; another package implements it by
depending on the defining contract crate.

## Contracts

A contract is a Rust trait annotated with `#[teilbar_ext_trait]`:

```rust
#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError>;
}
```

The macro generates:

- a `GreeterHandle` proxy that serializes requests and schedules calls;
- `GreeterRequest` / `GreeterResponse` wire enums;
- a `GreeterDispatcher` used by the guest runtime;
- a structural `HASH` over the method signatures and the current ABI version.

Implementations use `#[teilbar_ext_impl]`:

```rust
#[teilbar_ext_impl(Greeter)]
impl MyGreeter {
    async fn greet(&self, name: String) -> Result<String, ExtensionError> {
        Ok(format!("Hello, {name}"))
    }
}
```

An implementation may inject `&Cx` after `&self` to call other points:

```rust
async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError> {
    let other = cx.extension(EP_OTHER);
    other.greet(name).await
}
```

## Lifecycle

```rust
#[teilbar_ext(preload)]
pub fn preload(extension: &mut PreloadBuilder) {
    extension.register_extension_point(EP_GREETER);
}

#[teilbar_ext(load)]
pub fn load(extension: &mut ExtensionBuilder) {
    extension.register_extension(EP_GREETER, MyGreeter)
        .expect("matching contract");
}

#[teilbar_ext(unload)]
pub fn unload(_context: &mut UnloadContext) {}
```

- `preload` declares points before any load phase runs.
- `load` registers implementations. It is required.
- `unload` releases package-owned resources. The host owns teardown.

## Registration and routing

Each implementation is stored under a generated implementation id
(`type_name#counter`). Registering the same implementation type twice creates
two distinct targets. Use `register_extension_with_id` when a stable,
caller-chosen id is required. The guest returns a registration manifest with:

- declared points;
- typed interface descriptors (point, implementation id, hash, ABI version).

The host:

1. merges package point declarations;
2. rejects duplicate ids and conflicting contracts;
3. checks the host allowlist;
4. builds implementation routes;
5. resolves typed handles by point.

For a single point, the host owns the active-implementation policy. For a many
point, handles resolve to every active target.

## Everything is an extension

There is no “core extension” special case in Teilbar. The host can register its
own implementations through the same registry and typed interfaces, or it can
load them as packages. This is the model used by
[`teilbar-example`](../teilbar-example).
