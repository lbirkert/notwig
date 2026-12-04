# Introduction

The previous chapter described the pressures that make extension-based applications attractive and the reasons a shared foundation for them has been missing in Rust. This chapter describes the mechanism Teilbar provides.

Teilbar is a runtime and a UI composition model. It is not an application framework. It does not define a document model, a command system, a settings schema, or any domain-specific state. Those concerns remain in the application.

Under the *Everything Is An Extension* paradigm, the host declares points and contracts, and extensions provide implementations for them. An extension pack may be compiled to WebAssembly or to a native library, and the host selects the entrypoint it can execute. Calls between extensions are typed. Implementations registered in the same runtime are dispatched in process, while calls that cross an execution boundary are routed through the host scheduler. This allows applications to remain cross-platform and composable without giving up direct calls where they are available.

```rust
let host = ExtensionHost::load(root, &HostConfig::default())?;
for info in host.infos() {
    println!("{}: {:?}", info.id, info.status);
}
```

## Extension Points

Allowing arbitrary code to extend an application at arbitrary locations tends to produce inconsistent results. Extensions introduce their own layout, styling, and interaction patterns, and the application stops behaving as a coherent whole. Teilbar therefore requires the host to declare extension points explicitly.

An extension point is a named slot with a contract and a cardinality. The contract is typed, so an implementation built against a different version of the trait is rejected when its pack is loaded. Cardinality determines whether the point accepts one implementation or several.

```rust
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

Point identifiers are namespaced, as in `demo.status`, to reduce the risk that independently developed packs define the same slot.

## Extensions

An extension is an implementation of the trait associated with a point. The `#[teilbar_ext_trait]` attribute generates the communication and dispatch machinery; authors write ordinary Rust trait implementations with async methods.

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

When an implementation has been bound to a point and is active in a running application, it is referred to as an extension instance. The distinction identifies what a point currently holds rather than a separate kind of object.

## Extension Packs

An extension pack is the unit of distribution and installation. It is a ZIP archive containing a `pack.json` manifest and one or more target binaries. A pack contains extensions and declares the modifications they make to the application: additions, replacements, and dependencies. A single build function describes all of these declarations.

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_STATUS);
    pack.add(EP_STATUS, || VersionStatus);
}
```

`define` declares a point owned by the pack. `add` contributes an implementation. `replace` specifies that the pack's additions replace existing implementations on that point.

## The Runtime

The runtime connects the other three concepts. It discovers installed packs, validates their contracts and dependencies, loads an entrypoint supported by the host, and provides typed handles to registered implementations. Extensions call one another through a context, while the host composes their UI contributions into a single scene and performs the rendering.

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);
for status in cx.extensions(EP_STATUS)? {
    println!("{}", block_on(status.text())?);
}
```

Teilbar does not define what an application does. It defines how independently written pieces can be assembled into one application. The following chapters examine each piece in turn, beginning with the five core concepts.
