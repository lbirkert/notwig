# UI Builder

Status: locked design, not implemented. This document replaces the host-owned
surface/operation-import design. The old `UiHandle`, `UiSession`, `UiOp`,
`UiSurfaceExtension`, and `EP_NOTWIG_UI_SURFACE` APIs are not part of this
design and must be removed.

## Invariants

- Never perform a host import per UI element.
- Extension UI layout runs in the guest.
- The guest owns a reusable layout engine with host-provided font/theme assets.
- The host calls one root `AppExtension::draw` and does not know or enumerate
  individual extension draw methods.
- The shell recursively calls other extensions' named draw methods.
- UI draw methods move an owned `UiBuilder`; there is no `UiHandle` token.
- A child can resize and mutate the parent layout because it operates on the
  parent's current `UiBuilder`.
- `UiBuilder` is compact wire data: layout state, placed geometry, IDs,
  text/style references, and cursor/stack state only. It never carries font
  bytes, theme bytes, galleys, meshes, or textures.
- Fonts and theme are configured once per extension through `update_assets()`.
- The host paints from the returned builder; text is re-shaped by the host from
  the returned text, font, wrap, and color data.
- No separate UI extension point. Extensions use normal typed-trait methods.
- The host supplies the initial root `UiBuilder`.

## Root contract

```rust
pub trait AppExtension {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
```

`AppExtension` is registered on `EP_NOTWIG_APP`. The host invokes only this root
draw. The core shell implementation calls child extensions through generated
typed handles:

```rust
let ui = cx.extension(EP_CHILD).draw_child(ui).await?;
```

`Cx::get_extension` is renamed to `Cx::extension`; `Cx::get_extensions` is
renamed to `Cx::extensions`.

A named draw method is just a normal typed-trait method with the shape:

```rust
async fn draw_<name>(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
```

The host does not need to identify this method specially. The shell knows which
methods it calls, and the typed macro treats `UiBuilder` as ordinary wire data.

## Error handling

For now:

```rust
Result<UiBuilder, ExtensionError>
```

An error aborts the frame and consumes the builder. A future
`(UiBuilder, Result<(), ExtensionError>)` reply can preserve partial frames if
needed, but that is not part of this implementation.

## Guest layout engine

Split the reusable, no-paint layout core out of `notwig-renderer`:

- guest-compatible layout tree/builder;
- egui-compatible layout cursor, measure, and place behavior;
- serializable placed-node output;
- no egui painter, textures, or host state;
- text measurement through a small trait supplied by the guest runtime.

`notwig-renderer` becomes the host paint adapter over that layout core. The
guest layout engine is a long-lived object owned by the guest/extension runtime
and reused across frames.

`UiBuilder` should expose immediate-mode-style operations mirroring egui where
practical: columns, rows, scopes, labels, buttons, separators, spacers, and
explicit layout allocation. The exact widget set can grow without changing the
ownership model.

## Assets

Add an ABI method called by the host after the extension is loaded:

```text
update_assets(fonts, theme, pixels_per_point, version)
```

- `fonts`: host-loaded font bytes/config sufficient for guest text measurement.
- `theme`: bounded theme snapshot.
- `pixels_per_point`: host display scale.
- `version`: asset version; the guest reconfigures only when it changes.

The guest layout engine caches these assets. They are not sent with each draw.

## Child composition

The parent passes its current `UiBuilder` to the child; the child returns the
updated builder. This mirrors egui's shared layout behavior and lets the child
resize the parent without a separate measurement pass.

```text
Parent
  owns UiBuilder with current cursor/min_rect/layout stack
  calls child.draw_child(ui)
    child mutates layout and returns ui
  parent continues with the returned builder
```

The builder remains owned by exactly one task at a time. There is no aliasing
and no host-side builder.

## Why not a child-seeded builder + merge?

A child-seeded `UiBuilder` would receive only the child frame constraints
(`max_rect`, layout, id, style) and return its own builder/min_rect. The parent
would then advance its cursor by the child's returned size. This is exactly how
egui `scope` works, and it does **not** require a separate measurement pass.

It gives the same behavior for normal egui child layout, including a child
resizing its parent through its returned min rect. It does **not** give the child
arbitrary access to the parent's current builder state, siblings, or layout
stack. If that arbitrary mutation is required, the whole builder must move.

The locked design chooses whole-builder transfer because it preserves the most
egui-like behavior and allows a child to modify the parent builder directly. The
cost is serializing the current layout state on each named child draw, so
`UiBuilder` must stay compact and draws must be named/composed, never per
element.

## Removals

The implementation removes:

- `UiSurfaceExtension`, `UiSurfaceDescriptor`, `EP_NOTWIG_UI_SURFACE`;
- `UiHandle`, `UiSession`, `UiHostError`, child-frame/scope-floor APIs;
- `UiOp`, `UiLayout`, `UiPadding` as host-import operation types;
- native/browser `ui_op` imports;
- `notwig-ui::ui_tree` op-to-tree conversion;
- the host-owned UI surface development page;
- docs describing per-element host imports or surface registration.

The existing guest-egui panel path for device panels, audio sub-editors, and
bottom panels remains.

## Implementation phases

1. Add `UiBuilder` and the no-paint layout core; port the egui-compatible
   measure/place behavior and serialization tests.
2. Add guest text measurement and `update_assets()` to the ABI, native/browser
   hosts, and macro exports.
3. Add `EP_NOTWIG_APP` / `AppExtension`; rename the `Cx` getters.
4. Move the shell to the app contract and convert child draws to moving
   `UiBuilder`.
5. Paint the returned builder with the host renderer; re-shape text from wire
   data.
6. Remove the old operation-import path and update tests/docs.
7. Add headless tests for parent/child resizing, font parity, nested named
   draws, error abort, and app-shell recursion.

## Tests

- Builder move and resize semantics.
- Child min-rect expansion of parent.
- Nested named child draws.
- Font/theme asset versioning and guest measurement parity.
- Text re-shaping on the host.
- Stable IDs and rects in the returned builder.
- Error abort consumes the builder and leaves the host frame valid.
- ABI coverage on native and browser hosts.
