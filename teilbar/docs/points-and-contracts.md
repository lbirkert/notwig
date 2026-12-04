# Points and Contracts

A contract crate is the shared vocabulary between a host and its extensions.
It contains two kinds of items.

## Traits

```rust
#[teilbar_ext_trait]
pub trait Greeter {
    async fn greet(&self, cx: &Cx, name: String) -> Result<String, ExtensionError>;
}
```

The attribute asks Teilbar to generate the plumbing. You keep writing ordinary
async trait methods:

- the receiver is `&self`;
- an optional `Cx` context may come first;
- the remaining arguments and the return value are bitcode-serializable values;
- methods return `Result<T, ExtensionError>`.

The context is special: it exists to call *other* extensions. It is not sent
over the wire and it does not appear in the generated handle's methods. Callers
simply write `greeter.greet("Ada".into()).await`.

## Points

```rust
pub const EP_GREETER: ExtensionPoint<dyn GreeterDispatch> =
    ExtensionPoint::typed_many("com.example.greeter");
```

A point records a stable id and a cardinality:

- `typed_single` — at most one implementation is active;
- `typed_many` — every registered implementation is available.

The id should be namespace-shaped (`<pack-id>.<role>`) so two authors cannot
accidentally define the same slot.

## Contracts travel with points

A typed point carries a structural hash and an ABI version derived from the
trait's wire signatures. When an extension registers on a point built against a
different contract, the load fails with a clear error instead of decoding a
garbage payload.

Changing only the context argument does **not** change the wire contract. That
is intentional: context is injected locally.

## Host rules

The host decides which point ids it accepts. It may keep an allowlist, and it
checks that a pack's declared points are namespaced under the pack id unless the
host declared them. Your contract crate describes the shape; the host decides
what is allowed.
