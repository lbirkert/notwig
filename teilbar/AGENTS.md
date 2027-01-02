# AGENTS.md — building apps with Teilbar

This guide is for code in the `teilbar/` workspace: the runtime and the
extension SDK. Read [`docs/`](docs/) for the API reference; this file is about
how to compose an app.

## 1. Mental model

Teilbar has no built-in idea of "an application window" or "panes". An app
defines its own small traits, declares extension points for them, registers
implementations, and composes the result by calling those points from a root
extension.

- A **trait** is a capability: draw a pane, handle a command, provide a service.
  It is a plain Rust trait (no attribute). Methods are synchronous, take
  `&self`, optionally take `&ExtensionContext` as the first argument after
  `&self`, and return `Result<T, ExtensionError>`. Every extension trait is
  accompanied by an extension key.
- An **extension key** identifies an implementation. A unit key
  `#[teilbar_ext_key(Trait)] pub struct FooKey;` accompanies a singleton trait
  (exactly one implementation); a tuple key
  `#[teilbar_ext_key(Trait)] pub struct FooKey<'a>(&'a str);` addresses an
  open-ended family by stable string.
- A **point** is the older fixed-id form for slots indexed without a key:
  `#[teilbar_ext_point(PACK, Trait, count = …)]` on a unit struct. Prefer keys
  for new contracts; keys are the consistent form across Teilbar apps.
- An **implementation** is a type that implements the trait. Register it with
  `pack.adds(FooKey, || Arc::new(Impl))` or
  `pack.adds(FooKey("foo.bar"), || Arc::new(Impl))`.
- The **runtime** owns the catalog of direct typed implementations.
  `cx.extension(FooKey)` returns a borrowed reference guard that dereferences to
  `dyn Trait`. Call methods on it directly, passing `cx` explicitly when the
  trait method takes `&ExtensionContext`. Calls run in process and
  synchronously. There is no serialization, async scheduling, or `block_on`.

Teilbar is intentionally in-process only. WebAssembly and native dynamic-library
extensions were removed because they required an async RPC boundary, prevented
passing mutable references or framework types such as `egui::Ui`, and added
overhead to every call. See [`docs/in-process.md`](docs/in-process.md).

## 2. Recommended app structure

A typical app has three layers:

```
app contract/pack crate   traits + points + pack build (no UI implementation)
app implementation crate  host implementations of those traits
host shell crate          runtime setup, window, input, composition root
```

Keep each pane or system as its **own extension trait**. A root `App::draw`
should be short and only compose child points:

```rust
pub trait App {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut egui::Ui,
    ) -> Result<(), ExtensionError>;
}

impl App for RootApp {
    fn draw(
        &self,
        cx: &ExtensionContext,
        ui: &mut egui::Ui,
    ) -> Result<(), ExtensionError> {
        egui::TopBottomPanel::top("header").show_inside(ui, |ui| {
            cx.extension(HeaderKey).draw(cx, ui)
        }).inner?;
        cx.extension(ContentKey).draw(cx, ui)
    }
}
```

Traits may take mutable references, return borrowed data, and use the host's
UI types directly. For this reason extension implementations must live in the
same process and be compiled with the host application.

The root knows point ids and contracts, never concrete implementation types.
That is what makes implementations replaceable and testable.

## 3. Extension pack crate layout

Order matters for readability. In a contract crate:

1. **Extension traits** — one per pane or system, with docs.
2. **Extension keys** — one key per trait: a unit key for a singleton, or a
   tuple key for an open-ended family. (Fixed `#[teilbar_ext_point]` points
   remain supported for pre-key contracts.)
3. **Optional `load`** — a function that calls `pack.adds(...)` for the
   default implementations; `adds` declares keyed points automatically.

In any extension crate, `lib.rs` is wiring only: module declarations,
re-exports, and lifecycle entrypoints (`load`, `unload`, optional `reload`)
last. Implementations and their tests live in separate modules.

Prefer a **single pack** whose `build` function calls each module's `load` in
dependency order. Register defaults only when the app actually has a default;
a point with `count = 1..` needs no default implementation.

## 4. State discipline

**Only rely on state when absolutely needed.**

- Pass data as method arguments and return values. A pane that needs a value
  should call the service that owns it (`cx.extension(NavigationKey)
  .page()?`) rather than reading a global.
- One provider owns one piece of shared state. A single extension with a
  `Mutex` behind a point, reached through extension calls, is the model.
- `StateStore` / `cx.state::<T>()` is for host-owned data that genuinely must
  be shared across extensions without passing it through every call. A pack
  declares owned state with `pack.defines_state::<T>()`; the host may publish
  or replace it. Use state sparingly and document the owner.
- Declare one state object per responsibility. Do not replace a set of focused
  slices with one aggregate app-state object.
- Read-only extensions must not destructively remove shared state from the
  store. Read a clone or take a mutable borrow only for as long as needed.
- Do not use thread locals or global statics as a substitute for state passed
  through the runtime. Pass `&ExtensionContext` into methods that need to call
  other extensions or access shared state.
- Do not build a registry of callbacks in state and have extensions fetch a
  callback and delegate to it. Register a host implementation of the trait
  instead.

## 5. Composition patterns

- **Single provider:** `count = 1`, call `cx.extension(Point).method(...)`.
- **Many providers:** use an extension key family such as
  `#[teilbar_ext_key(Trait)] pub struct FooKey<'a>(&'a str);`, iterate
  `cx.extensions(FooKey(""))`, and let each contribute a row, label, or
  handler.
- **Nested panes:** each pane is a trait; the parent calls the child's point and
  draws into the `egui::Ui` it receives.
- **Services:** stateful behaviour (selection, navigation, active tab) is its
  own trait with a single provider. Panes call it instead of sharing memory.
- **Fallbacks:** if a point has no implementation and the app wants a default,
  either register a default implementation or handle the missing case in the
  caller.

## 6. Anti-patterns

- **STRICT: accessing another extension through its implementation type.**
  Never construct, store, or call another extension's concrete struct or
  `Arc<dyn Trait>` implementation. Always use its extension point and borrowed
  trait reference: `cx.extension(StatusBarKey)`, `cx.extensions(...)`.
- A registry in shared state that implementations fetch and call. Register a
  real implementation of the trait instead.
- Macros that paper over a one-off dispatch or layout problem. Keep the
  extension system declarations (`teilbar_ext_key`, `teilbar_ext_point`,
  `teilbar_ext_pack`); do not add local dispatch macros or a trait attribute.
  Extension traits are plain Rust traits.
- Drawing logic in `main.rs` or the window struct. The host sets up the runtime
  and input; extensions draw.
- Blocking or async wrappers around extension calls. Direct calls are
  synchronous.

## 7. Verification

After changing an app or extension:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For UI work, add a headless render test and compare exact pixels or the
tessellated vertices. Keep panes independently testable: a test should be able
to call one point's `draw` without constructing the whole app.
