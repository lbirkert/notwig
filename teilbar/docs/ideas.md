# The Five Ideas

Almost everything in Teilbar reduces to five words.

| Idea | In plain language |
| --- | --- |
| **Extension Trait** | A Rust trait that says what an implementation can do. |
| **Extension Point** | A named slot for implementations of one trait. |
| **Extension** | A value bound to a point. |
| **Extension Instance** | That same value once it is live on a point. |
| **Extension Pack** | The thing you ship and install: a collection of extensions and the changes they make. |

You can read them as a sentence:

> A **pack** contributes **extensions** to **points**. Each **point** is typed by
> a **trait**. Once bound, an extension is an **extension instance** the app can
> call.

## A point has a shape

A point says two things: its id and how many implementations it accepts.

```rust
pub const EP_HEADER: ExtensionPoint<dyn HeaderDispatch> =
    ExtensionPoint::typed_single("demo.header");

pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

`typed_single` means "one active implementation". `typed_many` means "all of
them". The `Dispatch` part of the type is generated for you; you only need to
write it in the point declaration.

## An extension is just an `impl`

```rust
impl Header for MyHeader {
    async fn draw(&self, mut ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        ui.label("Hello");
        Ok(ui)
    }
}
```

There is no registration macro on this block. The trait attribute generates the
dispatch glue; your implementation stays ordinary Rust.

## A pack collects the changes

```rust
#[teilbar_ext_pack]
fn build(pack: &mut ExtensionPackBuilder) {
    pack.define(EP_HEADER);
    pack.add(EP_STATUS, || VersionStatus);
}
```

`define` declares a point this pack owns. `add` contributes an implementation.
`replace` says "this pack's additions replace whatever is already on the
point". That is the whole authoring model.
