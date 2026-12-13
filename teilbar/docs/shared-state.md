# Shared state

Extension traits can only carry values that cross the ABI boundary. Some data
must live on the host and be shared by several extensions without being copied
through every call. Teilbar provides a host-owned [`StateStore`] for that.

State is keyed by the type's stable `std::any::type_name`, not by `TypeId`, so
the same key can later be shared across native and WASM boundaries. Access is
single-threaded from the extension point of view; the in-process store uses safe
guards today.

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
    pack.adds(MyPoint, || MyExtension);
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
impl MyExtension for MyImpl {
    async fn tick(&self, cx: &Cx) -> Result<(), ExtensionError> {
        if let Some(mut frame) = cx.state::<FrameState>() {
            frame.counter += 1;
        }
        Ok(())
    }
}
```

`cx.state::<T>()` returns `Option<StateMut<'_, T>>`, which dereferences mutably
to `T`. The guard keeps the state slot locked for the duration of the borrow.

Only state declared by a pack or published by the host is available. Accessing
an undeclared type returns `None`.

## In-process calls

`LocalRuntimeCalls::with_state(store)` exposes the same store when no full
`Runtime` is present. `StateStore::default()` creates an empty store.

## Borrowed host state

`StateStore` only holds owned `'static` values. A host can also expose a
borrowed frame view for the duration of one extension call with
`with_scoped` / `scoped_mut`:

```rust
use std::any::TypeId;
use teilbar::teilbar_ext::{Scoped, scoped::{with_scoped, scoped_mut}};

struct FrameKey;

let mut frame = MyFrameView { /* borrowed host data */ };
with_scoped(TypeId::of::<FrameKey>(), &mut frame, || {
    scoped_mut::<MyFrameView, _>(TypeId::of::<FrameKey>(), |view| {
        // ... use view ...
    });
});
```

The pointer is only valid inside the `with_scoped` closure.
