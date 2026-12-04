# Introduction

In the last chapter I tried to explain why applications end up with a plugin system bolted onto the side, and why the usual ways of doing that do not travel well. This chapter says what Teilbar actually is.

## What Teilbar is

Teilbar is a runtime and a UI composition model. It is not an application framework. There is no document model, no commands, no settings schema, and no opinion about what your domain objects are. You keep those in your application.

Everything is a plugin here. The host declares the slots and their contracts; extensions fill them. A pack can be compiled to WASM or to a native library, and the host picks the entrypoint it can run. Calls between extensions are typed. A local implementation is dispatched in process, a remote one goes through the host scheduler, so composing an application does not mean giving up performance. The same pieces can be assembled for a desktop build or a browser build without rewriting them.

```rust
let host = ExtensionHost::load(root, &HostConfig::default())?;
for info in host.infos() {
    println!("{}: {:?}", info.id, info.status);
}
```

## Extension Points

If users can extend anything, anywhere, you get inconsistency. One extension adds a button to the title bar, another draws a panel over it, a third replaces the status line with its own widget. That is not a composable application. It is a mess, and it feels worse than the fixed application you began with.

So the host declares points first. A point is a named slot with a contract and a cardinality. The contract is typed, which means an implementation built against a different version is rejected when the pack loads. The cardinality says whether the point holds one implementation or many.

```rust
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

I use namespace-shaped ids like `demo.status`. Two authors picking the same id is more common than you would think, and a prefix turns that into a rare accident.

## Extensions

An extension is an implementation of a point's trait, written as ordinary Rust. The `#[teilbar_ext_trait]` attribute on the trait handles the plumbing. Your implementation is still an `impl` block with an `async fn`.

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

Once it is bound to a point and live in the application, I call it an extension instance. I only bother with that distinction when I need to be precise about what a point currently holds.

## Extension Packs

A pack is what you ship: a ZIP with a `pack.json` manifest and one or more target binaries. It contains extensions, and it declares the changes they make — additions, replacements, dependencies. One function describes all of it.

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_STATUS);
    pack.add(EP_STATUS, || VersionStatus);
}
```

`define` declares a point the pack owns. `add` contributes an implementation. `replace` says this pack's additions take over the point. That is the whole authoring surface.

## The Runtime

The runtime connects the other three. It discovers installed packs, checks their contracts and dependencies, loads the entrypoint the host can run, and hands out typed handles. An implementation calls another extension through a context. The host composes the UI trees into one scene and paints it.

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);
for status in cx.extensions(EP_STATUS)? {
    println!("{}", block_on(status.text())?);
}
```

Teilbar does not decide what your application does. It decides how independently written pieces can become one application. The next chapters take each piece in turn, beginning with the five ideas in plain terms.
