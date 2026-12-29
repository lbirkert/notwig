# Shared state

Some data must live on the host and be shared by several extensions without
being copied through every call. Teilbar provides a host-owned `StateStore` for
that. State is keyed by the type's stable `std::any::type_name`, not by
`TypeId`. Each state object has its own lock slot, so several state values can
be mutably borrowed at the same time.

## Declaring state

A pack declares the state it owns:

```rust
#[derive(Default)]
struct FrameState {
    counter: u32,
}

#[teilbar_ext_pack(PACK)]
fn build(pack: &mut ExtensionPack) {
    pack.defines_state::<FrameState>();
    pack.adds(MyPoint, || std::sync::Arc::new(MyExtension));
}
```

When the runtime loads, declared defaults are inserted unless the host already
published a value. A host can publish or replace values directly:

```rust
let runtime = Runtime::builder(RuntimeConfig::default())
    .with_state(FrameState { counter: 7 })
    .build()?;

runtime.shared_state().set(FrameState { counter: 8 });
```

The store is cloneable; every clone refers to the same values.

## Accessing state

Extensions get mutable access through the call context:

```rust
#[teilbar_ext_trait]
pub trait Counter {
    fn tick(&self, cx: &ExtensionContext) -> Result<(), ExtensionError>;
}

impl Counter for MyExtension {
    fn tick(&self, cx: &ExtensionContext) -> Result<(), ExtensionError> {
        if let Some(mut frame) = cx.state::<FrameState>() {
            frame.counter += 1;
        }
        Ok(())
    }
}
```

`cx.state::<T>()` returns `Option<StateMut<'_, T>>`, which dereferences mutably
to `T`. The guard keeps only that state slot locked for the duration of the
borrow. Accessing an undeclared type returns `None`.
