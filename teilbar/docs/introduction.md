# Introduction

## Everything is an extension

Teilbar's central idea is that an application is built out of extensions. There
is no privileged core object. The shell, a header, a status line, a data source,
and a tool contributed by somebody you have never met all meet in the same way:
they implement a trait, they are bound to a point, and the runtime connects
them.

That sounds simple, but it changes what an application is. You no longer ship a
fixed set of features and a plugin API bolted onto the side. You ship a set of
slots and the contracts for those slots. The features are values that fill
them.

```rust
#[teilbar_ext_trait]
pub trait Status {
    async fn text(&self) -> Result<String, ExtensionError>;
}
```

This is the whole contract for one kind of contribution. An extension author
depends on this trait, not on your application.

What does that buy you? A user can replace one part of your application without
forking it. A third party can add a feature without rebuilding the host. Your
application stays useful as its surface grows, because growing the surface does
not mean editing the shell every time. When several applications agree on a
contract crate and a point id, one extension can be installed in all of them —
that is how an ecosystem centralizes instead of fragmenting into one plugin API
per application. The development cost drops because the contract is written
once and consumed by many hosts and many extensions.

## Why Rust does not already do this

Rust has good raw material for this: traits describe boundaries precisely, and
the compiler checks both sides. But as far as I know there is no widely used
Rust library whose default mode is extension-based applications. The pieces
that would make one are missing or hostile.

The obvious approach is a dynamic library. In Rust that is already a problem.
There is no stable Rust ABI, so a library and its host must be compiled from the
same compiler version with matching types and flags, or you get undefined
behaviour. People work around it by exposing a C-shaped interface, but then all
the Rust types you wanted to share disappear, and version skew becomes a
runtime failure instead of a compile error. An in-process dylib also shares its
address space with the host: it can hold a pointer into host memory, corrupt
state, or crash the whole application. That is a real safety cost, not a
theoretical one.

The browser is worse. There are no dylibs, no `dlopen`, and no shared address
space. WASM modules do not link to each other the way native libraries do. You
can add Web Workers and shared memory, but the coordination code quickly
becomes the application. Any extension design that assumes threads and shared
pointers has to be rewritten from scratch for the browser.

Then there is UI. egui works perfectly well inside one WASM module, but it is
an immediate-mode API tied to a host-side `egui::Context`: fonts, textures,
painter state, input state, and focus all live there. You cannot hand that
context across a WASM boundary and let a guest draw into it. If you let every
extension draw raw egui widgets, you also lose consistency — each one picks its
own spacing, its own styling, its own idea of layout, and the application starts
to feel like several applications glued together.

```rust
// This is not the boundary Teilbar exposes:
fn draw(ui: &mut egui::Ui) { /* needs the host's egui context */ }
```

So the boundary has to be smaller than a UI toolkit. It has to be data in, data
out, with the host doing the painting.

## The scope of Teilbar

Teilbar is a runtime and a UI composition model. It is not an application
framework. It has no document model, no commands, no settings schema, and no
notion of what your domain objects are. You keep those in your application.

"Everything is a plugin" here means the host declares the slots and the
contracts; extensions fill them. The runtime loads those extensions from packs,
routes typed calls between them, and lets them describe UI without giving them
the host's painter. A pack can be compiled to WASM or to a native library, and
the host chooses the entrypoint it can run. Typed calls take the fastest path
available — a local implementation is dispatched in process, a remote one goes
through the host scheduler — so composing an application does not mean giving
up performance.

```rust
let host = ExtensionHost::load(root, &HostConfig::default())?;
for info in host.infos() {
    println!("{}: {:?}", info.id, info.status);
}
```

## Extension Points

If you let users extend anything they want, everywhere they want, you get
inconsistency. One extension adds a button to the title bar, another draws a
panel over it, a third replaces the status line with its own widget. The result
is not a composable application; it is a mess that feels worse than the fixed
application you started with.

So Teilbar asks the host to declare points first. A point is a named slot with
a contract and a cardinality. The contract is typed, so an implementation built
against a different version is rejected at load time. The cardinality says
whether the point holds one implementation or many.

```rust
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

I use namespace-shaped ids like `demo.status`. That keeps two authors from
accidentally inventing the same slot.

## Extensions

An extension is an implementation of a point's trait. You write it as ordinary
Rust. The `#[teilbar_ext_trait]` attribute on the trait generates the plumbing;
your implementation stays an `impl` block with an `async fn`.

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

Once it is bound to a point and live in the application, I call it an extension
instance. The distinction only matters when you are being precise about what a
point currently holds.

## Extension Packs

A pack is the unit you ship. It is a ZIP with a `pack.json` manifest and one or
more target binaries. It contains extensions, and it declares the changes those
extensions make to the application — additions, replacements, and dependencies.
One function describes all of it.

```rust
#[teilbar_ext_pack]
pub fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_STATUS);
    pack.add(EP_STATUS, || VersionStatus);
}
```

`define` declares a point the pack owns. `add` contributes an implementation.
`replace` says this pack's additions take over the point. That is the whole
authoring surface.

## The runtime

The runtime is what connects the other three. It discovers installed packs,
checks their contracts and dependencies, loads the entrypoint the host can run,
and hands out typed handles. An implementation calls another extension through
a context; the host composes the UI trees into one scene and paints it.

```rust
let cx = extension.root_cx(Arc::new(LocalHostCalls), 1);
for status in cx.extensions(EP_STATUS)? {
    println!("{}", block_on(status.text())?);
}
```

That is the scope of Teilbar. It does not decide what your application does. It
decides how independently written pieces can safely become one application. The
next chapters walk through each piece in more detail, starting with the five
ideas in plain terms.
