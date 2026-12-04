# UI Builder

Status: design locked; stages 1-3, host paint, and old-path removal are
implemented. The app shell migration and input routing remain. This document
replaces the host-owned surface/operation-import design. The old `UiHandle`,
`UiSession`, `UiOp`, `UiSurfaceExtension`, and `EP_NOTWIG_UI_SURFACE` APIs have
been removed.

## Invariants

- Never perform a host import per UI element.
- Extension UI layout runs in the guest.
- The guest owns a reusable layout engine with host-provided font/theme assets.
- The host calls one root `AppExtension::draw` and does not know or enumerate
  individual extension draw methods.
- The shell recursively calls other extensions' named draw methods.
- UI draw methods take and return an owned `UiBuilder`; there is no `UiHandle`
  token.
- `UiBuilder::child()` creates a constrained child builder at the parent's
  current layout point. The parent builder is not moved.
- `UiBuilder::add(child)` merges a returned child builder into the parent and
  advances/expands the parent by the child's returned size.
- A child can resize its parent through its returned size, but it cannot mutate
  the parent's existing cursor, siblings, or layout stack.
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
let child = ui.child();
let child = cx.extension(EP_CHILD).draw(child).await?;
ui.add(child);
```

`Cx::extension` and `Cx::extensions` are the getter names.

A named draw method is just a normal typed-trait method with the shape:

```rust
async fn draw_<name>(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
```

The shell uses whatever names the extension exposes, for example `draw`,
`draw_inspector`, or `draw_region`. The name is not part of the host contract.

The host does not need to identify this method specially. The shell knows which
methods it calls, and the typed macro treats `UiBuilder` as ordinary wire data.

## Error handling

For now:

```rust
Result<UiBuilder, ExtensionError>
```

A child draw error discards only the child builder; the parent builder remains
valid. A root app draw error aborts the frame. A future
`(UiBuilder, Result<(), ExtensionError>)` reply can preserve partial child
frames if needed, but that is not part of this implementation.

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

`UiBuilder` exposes immediate-mode-style operations without closures:
columns, rows, stacks, labels, buttons, separators, spacers, and explicit
layout allocation. Container methods return child builders that the caller
fills and merges with `ui.add(child)`, so nested child draws can await extension
calls. The exact widget set can grow without changing the ownership model.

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

The parent retains its builder and creates a constrained child at the current
layout point:

```rust
let child = ui.child();
let child = cx.extension(EP_CHILD).draw(child).await?;
ui.add(child);
```

`child()` snapshots the child frame from the parent's current layout state:
`max_rect`, layout, generated id salt, style/theme references, clip rect, and
spacing. The child lays out in that frame and returns its builder with its
placed nodes and `min_rect`.

`add(child)` merges the child's nodes at the insertion point and advances the
parent cursor by the child's returned size. If the child overflowed the frame,
the parent's `min_rect`/`max_rect` expand. This is egui's `scope` behavior:
intrinsic sizing, one layout call, no separate measurement pass.

The parent builder always stays owned by the parent task. The child builder is
moved to the child and moved back as the return value. There is no aliasing and
no host-side builder.

## Alternative: whole-builder transfer

Passing the parent's current `UiBuilder` into the child and returning it would
let the child mutate the parent's existing cursor, siblings, and layout stack
directly. That is more powerful than egui child scopes, but it serializes the
full accumulated builder on each named child draw.

The locked design chooses the smaller child-seeded builder plus `add()` merge.
It preserves normal egui child layout and parent resizing without a separate
measurement pass. Whole-builder transfer is only needed if arbitrary parent tree
mutation becomes a real requirement.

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

### Stage 1: `notwig-ui-layout` (done)

Create the no-paint layout core:

- serializable `UiNode`, `UiKind`, `PlacedNode`, `PlacedKind`, `UiColor`,
  `UiFont`, and `UiTextStyle`;
- `TextMeasurer` abstraction;
- ported egui `Layout`, `Region`, `Placer`, and `LayoutUi`;
- measure/place/scene construction without egui painter or host state;
- tests for columns, rows, stacks, scroll, text metrics, padding, and guest
  leaves.

The crate has no `notwig-ext`, `notwig-ui`, project, or host dependency.

### Stage 2: guest `UiBuilder` (done)

Add the guest-owned builder and reusable layout engine:

- `UiBuilder::child()` and `UiBuilder::add(child)`;
- layout/cursor/min-rect state and serializable builder snapshots;
- immediate-mode operations for columns, rows, scopes, labels, buttons,
  separators, spacers, and guest leaves;
- one-time font/theme/scale asset state and guest text measurement;
- tests for child min-rect expansion, add/merge, nested child builders, and
  serialization round trips.

### Stage 3: app ABI (done except app-side asset source)

Add `EP_NOTWIG_APP` / `AppExtension`, rename the `Cx` getters to `extension` /
`extensions`, and add the `update_assets(fonts, theme, pixels_per_point,
version)` ABI method to native/browser hosts and macro exports.

### Stage 4: shell composition (pending)

Move the shell to the app contract. The host calls only the shell's `draw`.
The shell uses `ui.child()` and `ui.add(cx.extension(EP_...).draw(child).await?)`
for named child draws. Add headless parent/child resize and error-abort tests.

### Stage 5: host paint (done)

Make `notwig-renderer` consume the no-paint layout output and paint it with
egui. Re-shape text from the returned text/font/wrap/color data. Add paint and
text-parity tests.

### Stage 6: removal and docs (code removal done; docs rewritten)

Remove `UiHandle`, `UiSession`, `UiOp`, `UiSurfaceExtension`,
`EP_NOTWIG_UI_SURFACE`, `ui_op` imports, `notwig-ui::ui_tree`, and the old
surface documentation. Rewrite the UI development page around `UiBuilder` and
the app shell call graph.

### Stage 7: verification (pending ABI/app coverage)

Add ABI coverage on native and browser hosts, plus parent/child resizing, font
parity, nested named draws, error abort, and app-shell recursion tests.

## Tests

- Child builder seed and `add()` merge semantics.
- Child min-rect expansion of parent.
- Parent builder remains valid when a child draw fails.
- Nested named child draws.
- Font/theme asset versioning and guest measurement parity.
- Text re-shaping on the host.
- Stable IDs and rects in the returned builder.
- Error abort consumes the builder and leaves the host frame valid.
- ABI coverage on native and browser hosts.
