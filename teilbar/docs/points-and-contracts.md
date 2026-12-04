# Points and Contracts

I put traits and point ids in a contract crate. That crate is the only thing an extension author needs to depend on. They don't need my application, my window type, or my state. That is deliberate: the smaller the contract, the more freedom everyone has.

A trait looks like this:

```rust
#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError>;
}
```

I write ordinary async Rust. The receiver is `&self`. If the implementation needs to call another extension, I put `cx: &Cx` immediately after it. The rest are ordinary values that can go over the wire, and the return type is `Result<T, ExtensionError>`.

The context is the odd one out, and that is on purpose. It exists so an implementation can reach other points. It never goes into a request and never leaves the process. When someone calls the generated handle, they write:

```rust
let greeter = cx.extension(EP_GREETER);
let text = greeter.greet("Ada".into()).await?;
```

No `cx` argument at the call site. The handle is just the wire-shaped part of the trait.

A point is where that trait becomes a slot in an application:

```rust
pub const EP_GREETER: ExtensionPoint<dyn GreeterDispatch> =
    ExtensionPoint::typed_many("com.example.greeter");
```

I use namespace-shaped ids, usually `<pack-id>.<role>`. Two people picking the same id is surprisingly common once a project gets popular, and a prefix makes that a rare accident instead of a daily one.

The `typed_` part matters too. It records a hash and an ABI version from the trait's wire signatures. If someone builds an extension against a different version of `Greeter`, Teilbar notices while loading instead of trying to decode a payload that no longer matches. Changing only the context argument does not change that hash, which is what I want: the context is local to the runtime.

The host is still in charge of which points it accepts. It can keep an allowlist, and it checks that a pack's own points sit under that pack's id unless the host declared them. I think of the contract crate as describing *shape* and the host config as deciding *policy*.

One last detail: the `Dispatch` name in the point type is generated alongside the trait. You will see it in every point declaration, but you will never implement it. It is the quiet piece of glue that lets a plain Rust trait travel across a process boundary.
