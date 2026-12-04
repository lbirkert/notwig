# The Five Ideas

Let me introduce the vocabulary by describing something I actually build.

Suppose I have an editor and I want other people to contribute lines to its footer. I start by writing a trait:

```rust
#[teilbar_ext_trait]
pub trait Status {
    async fn text(&self) -> Result<String, ExtensionError>;
}
```

That trait is the **Extension Trait**. It says what an implementation must be able to do. Nothing more. It does not say where the text goes or who asked for it.

Next I put a slot in my application:

```rust
pub const EP_STATUS: ExtensionPoint<dyn StatusDispatch> =
    ExtensionPoint::typed_many("demo.status");
```

That is an **Extension Point**. The `many` tells Teilbar that I want every contribution, not just the first one. The `StatusDispatch` part is generated from my trait. I never write it myself.

Now someone writes this:

```rust
pub struct VersionStatus;

impl Status for VersionStatus {
    async fn text(&self) -> Result<String, ExtensionError> {
        Ok("Teilbar 1.0".into())
    }
}
```

`VersionStatus` is an **Extension**. Once it is bound to `demo.status` and my app starts calling it, it becomes an **Extension Instance**. I use those two names almost interchangeably: the first is what I wrote, the second is what is live.

Finally, the person who wrote `VersionStatus` packages it. The ZIP they hand me is an **Extension Pack**. Installing the pack is how its extensions reach my application.

So the five ideas fit together like this:

```text
trait  ──types──▶  point  ◀──binds── extension
                                      │
                                      └── live on the point: instance

pack ──carries──▶ extension
```

When I talk about what a pack contributes, I say *extension*. When I talk about what a point currently holds, I say *instance*. That is the entire distinction.

One more thing about points: a point can be `typed_many`, like the footer, or `typed_single`, like a header that should only have one owner. I'll get into what happens when two packs want the same single point later. For now, just know that the choice is yours, and it lives in your contract crate.
