# AGENTS.md — building apps with Teilbar

This guide is for code in the `teilbar/` workspace: the runtime, the extension
SDK, the UI builder, and apps built on top of them (including `teilbar-example`
and Notwig). Read [`README.md`](README.md) and the mdBook under [`docs/`](docs/)
for the API reference; this file is about **how to compose an app**.

## 1. Mental model

Teilbar has no built-in idea of "an application window" or "panes". An app
defines its own small traits, declares extension points for them, registers
implementations, and composes the result by calling those points from a root
extension.

- A **trait** is a capability: draw a pane, read a selection, provide a service.
  Declare it with `#[teilbar_ext_trait]`. Its methods are `async fn`, take
  `&self`, optionally take an extension context as the first argument after
  `&self`, and return `Result<T, ExtensionError>`.
- A **point** is a stable id for one slot or many slots of that trait. Declare
  it on a unit struct with `#[teilbar_ext_point(PACK, Trait, count = …)]`. Do
  not write an explicit `id = "..."`; the id is derived from the pack id and the
  point name.
- An **implementation** is a type that implements the trait. Register it with
  `pack.adds(Point, || Impl)`. `count = 1` means one implementation;
  `count = 1..` means several contributions.
- The **runtime** owns the routing table. `cx.extension(Point)` returns a
  handle; call its methods with `block_on(...)` in synchronous hosts or `.await`
  inside another extension. Multi-provider families are addressed with
  extension keys.
- An **extension key** identifies one implementation by a stable string instead
  of a fixed point and count: `#[teilbar_ext_key(Trait)] pub struct FooKey<'a>(&'a str);`.
  Register with `pack.adds(FooKey("foo.bar"), || Impl)`, resolve one with
  `cx.extension(FooKey("foo.bar"))`, and list a family with
  `cx.extensions::<FooKey<'_>>()?` (ordered by key hash). Prefer keys when the
  number of implementations is open-ended, such as commands.

## 2. Recommended app structure

A typical app has three layers:

```
app contract/pack crate   traits + points + pack build (no UI implementation)
app implementation crate  host implementations of those traits
host shell crate          runtime setup, window, input, composition root
```

`teilbar-example` is the reference:

- `teilbar-example/src/ext-core/contract.rs` defines `PACK`, the traits (`App`,
  `Header`, `Sidebar`, `Content`, `Navigation`, `Status`) and their points.
- The sibling files in `ext-core/` implement each trait in its own module.
- `main.rs` builds the pack with `defines` + `adds`, builds the runtime, and on
  each frame calls only `cx.extension(AppEp).draw(builder)` through `UiHost`.
  The root extension calls the other points; the host never draws panes itself.

Keep each pane or system as its **own extension trait**. A root `App::draw`
should be a short composition:

```rust
async fn draw(&self, cx: &ExtensionContext, ui: UiBuilder) -> Result<UiBuilder, ExtensionError> {
    let mut ui = ui.styled_column(style.root);
    let child = cx.extension(HeaderEp).draw(ui.child()).await?;
    ui.add(child);
    let child = cx.extension(SidebarEp).draw(ui.child()).await?;
    ui.add(child);
    let child = cx.extension(ContentEp).draw(ui.child()).await?;
    ui.add(child);
    Ok(ui)
}
```

The root knows point ids and contracts, never concrete implementation types.
That is what makes implementations replaceable and testable.

## 3. Extension pack crate layout

Order matters for readability. In a contract crate:

1. **Extension traits** — one per pane or system, with docs.
2. **Extension points** — one unit struct per trait, with `count`.
3. **Optional `load`** — a function that calls `pack.defines(...)` for every
   point and `pack.adds(...)` for the default implementations.

In any extension crate, `lib.rs` is wiring only: module declarations,
re-exports, and lifecycle entrypoints (`load`, `unload`, optional `reload`)
last. Implementations and their tests live in separate modules.

Prefer a **single pack** whose `build` function calls each module's `load` in
dependency order. Register defaults only when the app actually has a default;
a point with `count = 1..` needs no default implementation.

Use preludes instead of long import lists:

```rust
use teilbar::prelude::*;   // types, traits, macros, and UI when the `ui` feature is on
```

For Notwig code, `notwig_ext_core::prelude::*` builds on that and adds the
domain contracts. When adding a type that many modules need, add it to the
appropriate prelude rather than repeating imports.

The context type is `ExtensionContext` (formerly `Cx`); the proc-macro
recognises it as the task context. The registry/RPC view is `RegistryContext`.
`teilbar::prelude` re-exports `teilbar_ext::prelude::*` and
`teilbar_ui::prelude::*` under the `ui` feature, including the macros,
`ExtensionContext`, `ExtensionError` and `UiBuilder`. An `async fn` body may
be entirely synchronous — the macro rewrite to `fn -> impl Future` supports it;
do not add fake awaits such as `::core::future::ready(()).await`.

## 4. State discipline

**Only rely on state when absolutely needed.**

- Pass data as method arguments and return values. A pane that needs a value
  should call the service point that owns it (`cx.extension(NavigationEp)
  .page().await?`) rather than reading a global.
- One provider owns one piece of shared state. `NavigationService` in the
  example is the model: a single extension with a `Mutex` behind a point,
  reached through extension calls.
- `StateStore` / `cx.state::<T>()` are for host-owned data that genuinely must
  be shared across the extension boundary. A pack declares owned state with
  `pack.defines_state::<T>()`; the host may publish or replace it. Use state
  sparingly and document the owner.
- Scoped state (`with_scoped`) is only for borrowed host data that cannot be
  owned by the store. Keep it scoped to one call and use it only when the
  contract requires it.
- Do **not** build a registry of callbacks in state and have extensions fetch a
  callback and delegate to it. That is indirection for its own sake: the
  extension is supposed to draw or compute the thing itself. If a host must
  provide the drawing, register a host implementation of the trait itself.
- Do not use thread locals or global statics as a substitute for state passed
  through the runtime. One exception is a frame-scoped context installed by the
  host for the duration of a draw; keep it narrow and restore the previous
  value.

## 5. Composition patterns

- **Single provider:** `count = 1`, call `cx.extension(Point).method(...)`.
- **Many providers:** use an extension key family such as
  `#[teilbar_ext_key(Trait)] pub struct FooKey<'a>(&'a str);`, iterate
  `cx.extensions::<FooKey<'_>>()?`, and let each contribute a row, label, or
  handler.
- **Nested panes:** each pane is a trait; the parent calls the child's point and
  adds the returned `UiBuilder` to its own tree.
- **Services:** stateful behaviour (selection, navigation, active tab) is its
  own trait with a single provider. Panes call it instead of sharing memory.
- **Fallbacks:** if a point has no implementation and the app wants a default,
  either register a default implementation or handle the missing case in the
  caller. Do not invent a "drawer registry" in shared state.

## 5.1 UI extension structure (precise rules)

- One file per extension: trait, point, and implementation, in that order. The
  `draw` method contains the UI add-on so it can be read directly.
- Compose children only with `cx.extension(ChildEp).draw(child)`. Never reach
  another extension through its concrete struct or a stored trait object.
- Use `ui_scope!(ui.row(...), { ... })` / `ui_scope!(ui.column(...), { ... })`
  for nested UI. Do not manually create a child builder, fill it, then call
  `ui.add(child)`.
- A large `draw` may be split into private helper methods on the same
  extension struct in a separate `impl` block. That is the only indirection
  allowed; reusable widgets are the other. No registry, drawer, or region
  abstraction.
- Do not model drawing as "panels". `UiBuilder` already provides input, style,
  fonts and painting; serialized panel frames and guest egui contexts are
  redundant. Extensions draw directly into the host builder.
- Use state only when the drawing contract needs host-owned data that cannot be
  an argument. Access scoped state inline; do not add a helper just to pass it.
- Async trait methods may be fully synchronous; no fake `ready(())` awaits.
- STRICT: never use `block_on` inside extension code. Use `.await`; `block_on`
  deadlocks external/WASM extensions.
- Import `teilbar::prelude::*`; it provides `ExtensionContext`,
  `ExtensionError`, `UiBuilder`, and the extension macros.

## 6. Anti-patterns

- **STRICT: accessing another extension through its implementation type.**
  Never construct, store, or call another extension's concrete struct or
  `Arc<dyn Trait>` implementation. Always use its extension point and trait
  handle: `cx.extension(StatusBarEp)`, `cx.extensions(...)`. This applies to
  the root/shell extension too — composition is done with extension calls,
  not by passing implementation objects around.
- A `PaneDrawer`-style registry in shared state that implementations fetch and
  call. Register a real implementation of the trait instead.
- Macros that paper over a one-off layout or dispatch problem. Keep the
  extension system macro-generated (`teilbar_ext_trait`, `teilbar_ext_point`,
  `teilbar_ext_pack`); do not add local dispatch macros for panes.
- Long flat re-export lists when a prelude exists.
- Drawing logic in `main.rs` or the window struct. The host sets up the runtime
  and input; extensions draw.
- `guest_egui` or raw `egui` widgets inside `UiBuilder` panes when an
  equivalent `UiBuilder` primitive exists.

## 7. Verification

After changing an app or extension:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For UI work, add a headless render test using `egui::Context` + `RawInput` and
compare exact pixels or the tessellated vertices. Keep panes independently
testable: a test should be able to call one point's `draw` and inspect its
`UiBuilder` scene without constructing the whole app.
