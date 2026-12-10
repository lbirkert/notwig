# Shared state

Extension traits can only carry values that cross the ABI boundary. Hosts often
also need to give extensions read access to frame-local or long-lived services
that must **not** become part of a wire payload. Teilbar provides `SharedState`
for this.

## Publishing state

A runtime owns one shared state table. Values are keyed by their concrete type:

```rust
use teilbar::{Runtime, RuntimeConfig};
use teilbar::teilbar_ext::SharedState;

let state = SharedState::default();
state.set(MySnapshot { frame: 42 });

let runtime = Runtime::builder(RuntimeConfig::default())
    .with_state(MySnapshot { frame: 42 })
    .build()?;

// Hosts can replace a value for the next frame.
runtime.shared_state().set(MySnapshot { frame: 43 });
```

`SharedState` is `Clone`; all clones see the same table.

## Consuming state

Every extension call receives a `Cx`. Extensions read published values by type:

```rust
impl MyExtension for MyImpl {
    async fn draw(&self, cx: &Cx, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
        if let Some(snapshot) = cx.state::<MySnapshot>() {
            // ... draw using the snapshot ...
        }
        Ok(ui)
    }
}
```

`Cx::state::<T>()` returns `Arc<T>`, so the value can be kept after the call.
Local in-process runtimes use `LocalRuntimeCalls::with_state(state)` to expose
the same table when no full `Runtime` is present.

State is a read/write table owned by the host. Extensions can read it, but
mutations must go through normal extension calls or host-owned handles so the
host keeps authority over application state.

## Borrowed host state

`SharedState` only holds owned `'static` values. A host can also expose a
borrowed frame view (for example a UI state that owns `&mut` references) for the
duration of one extension call:

```rust
use std::any::TypeId;
use teilbar::teilbar_ext::{Scoped, scoped::{with_scoped, scoped_mut}};

struct FrameKey;

let mut frame = MyFrameView { /* borrowed host data */ };
with_scoped(TypeId::of::<FrameKey>(), &mut frame, || {
    // Any extension invoked here can read the borrowed value:
    scoped_mut::<MyFrameView, _>(TypeId::of::<FrameKey>(), |view| {
        // ... use view ...
    });
});
```

The key is a stable marker type chosen by the host contract; `T` passed to
`scoped_mut` must be the type installed by `with_scoped`. The pointer is only
valid inside the `with_scoped` closure.
