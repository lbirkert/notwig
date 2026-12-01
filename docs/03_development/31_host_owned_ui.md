# Host-Owned UI Surfaces

Status: the typed surface contract, wire operation log, host builder session,
renderer tree conversion, and egui-backed renderer are implemented. Package
surface registration, guest-side `UiHandle` builder methods, native/browser
`ui_op` imports, input/action routing, and app rendering are still being wired.
Until those land, package UI uses the existing guest-egui panels.

This page describes the host-owned UI path from an extension draw call to pixels
on the host painter. It is the development reference; author-facing recipes live
in [`02_extensions`](../02_extensions/00_overview.md).

## 1. Two UI models

Notwig has two extension UI transports.

| Model | Guest owns | Host receives | Current use |
| --- | --- | --- | --- |
| Guest-egui panel | A private `egui::Context`, widgets, layout, and paint | Validated tessellated meshes, texture deltas, and actions | Device panels, audio sub-editors, bottom panels |
| Host-owned surface | A bounded operation log built through `UiHandle` | `UiOp` operations and a `UiContext` | New surface path; host wiring in progress |

The host-owned path exists so the host can own layout, theme application,
scrolling, accessibility, hit regions, and future compositing without giving the
guest an `egui::Ui` or host pointers. It is not a promise that arbitrary egui
widgets can be serialized. Complex custom drawing remains an explicit guest-egui
leaf: the surface reserves a rectangle and the existing panel-frame compositor
paints the guest texture inside it.

## 2. Layers

```mermaid
flowchart TD
  Author["UiSurfaceExtension<br/>guest implementation"]
  Wire["UiOp / UiLayout / UiPadding<br/>UiContext / UiHandle"]
  Session["UiSession<br/>host builder and validation"]
  Bridge["notwig-ui::ui_tree<br/>operation log to UiNode"]
  Renderer["notwig-renderer<br/>measure, place, paint"]
  Egui["egui fonts and Painter"]
  Leaf["guest-egui leaf<br/>PanelFrame compositor"]

  Author -->|generated typed handle| Wire
  Wire -->|host imports| Session
  Session -->|Vec<UiOp>| Bridge
  Bridge -->|UiNode| Renderer
  Renderer -->|galleys and shapes| Egui
  Session -.->|guest leaf key + rect| Leaf
```

The dependency direction is deliberate:

- `notwig-ext-api` owns the author-facing contract and portable wire types.
- `notwig-ext` owns `UiSession` and never depends on the renderer or `notwig-ui`.
- `notwig-ui` owns the app-side conversion from `UiOp` to `notwig-renderer`.
- `notwig-renderer` owns layout and painting and never depends on extension
  types.

## 3. Author contract

`UiSurfaceExtension` is a typed extension trait on `EP_NOTWIG_UI_SURFACE`:

```rust
pub trait UiSurfaceExtension {
    async fn descriptor(&self) -> Result<UiSurfaceDescriptor, ExtensionError>;

    async fn draw(
        &self,
        context: UiContext,
        ui: UiHandle,
    ) -> Result<(), ExtensionError>;
}
```

Implementations may inject `&Cx` after `&self`:

```rust
#[notwig_ext_impl(UiSurfaceExtension)]
impl ChildSurface {
    async fn descriptor(&self) -> Result<UiSurfaceDescriptor, ExtensionError> {
        Ok(UiSurfaceDescriptor {
            id: "com.example.child-surface".into(),
            title: "Child Surface".into(),
            default_size: [240.0, 120.0],
            extension_id: None,
        })
    }

    async fn draw(
        &self,
        cx: &Cx,
        context: UiContext,
        ui: UiHandle,
    ) -> Result<(), ExtensionError> {
        let _ = (cx, context, ui);
        // Builder methods are added with the ui_op host imports.
        Ok(())
    }
}
```

`#[notwig_ext_trait]` generates the wire request, response, dispatcher, and
`UiSurfaceExtensionHandle`. The generated `draw` method is an async task call:
it bitcode-encodes `{ context, ui }`, invokes the host transport, waits for the
child task, and decodes the response. `UiContext` and `UiHandle` are plain wire
values, not host pointers.

`UiContext` carries:

- `revision`: the document revision used for the frame;
- `size`: the host-provided surface size in points;
- `theme`: the bounded host theme snapshot;
- `data`: bounded opaque surface data, if the host surface uses it.

`UiHandle` is a `Copy` host builder token:

```rust
pub struct UiHandle {
    builder: u64,
    generation: u32,
}
```

It contains no UI state. The host checks both fields before accepting an
operation, so a handle from a finished surface cannot mutate a new one.

`UiSurfaceDescriptor` supplies the stable surface id, title, default size, and
the host-injected owning extension id. The host validates ids and sizes before
publishing a surface.

### Wire operations

The portable operation log is serializable and render-neutral:

```rust
pub enum UiOp {
    Begin { layout: UiLayout },
    End,
    Label { text: String },
    Separator,
    Spacer { size: [f32; 2] },
    Button { id: String, label: String, enabled: bool },
    GuestEgui { key: String, size: [f32; 2] },
}

pub enum UiLayout {
    Column { gap: f32, padding: UiPadding },
    Row { gap: f32, padding: UiPadding },
    Stack { padding: UiPadding },
    ScrollVertical,
    ScrollHorizontal,
}

pub struct UiPadding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
```

`UiOp::validate` rejects non-finite or negative geometry, oversized text, empty
button ids, and empty guest-egui keys. The host applies the same validation again
at the session boundary.

## 4. Parent and child example

A parent surface composes a child by resolving the child's typed handle and
passing the same `UiHandle` and a child-sized `UiContext`:

The child is the `ChildSurface` implementation from section 3, registered on
the same point. Its draw emits child operations once the guest builder methods
land.

```rust
use notwig_ext_api::{
    Cx, ExtensionError, ExtensionPoint, UiContext, UiHandle, UiSurfaceExtension,
    notwig_ext_impl,
};

pub const EP_EXAMPLE_CHILD_SURFACE: ExtensionPoint<dyn UiSurfaceExtension> =
    ExtensionPoint::typed("com.example.ui.child_surface");

#[derive(Default)]
struct ParentSurface;

#[notwig_ext_impl(UiSurfaceExtension)]
impl ParentSurface {
    async fn descriptor(&self) -> Result<notwig_ext_api::UiSurfaceDescriptor, ExtensionError> {
        Ok(notwig_ext_api::UiSurfaceDescriptor {
            id: "com.example.parent-surface".into(),
            title: "Parent Surface".into(),
            default_size: [480.0, 240.0],
            extension_id: None,
        })
    }

    async fn draw(
        &self,
        cx: &Cx,
        context: UiContext,
        ui: UiHandle,
    ) -> Result<(), ExtensionError> {
        let child = cx.get_extension(EP_EXAMPLE_CHILD_SURFACE);
        child.draw(context, ui).await
    }
}
```

In the target host integration, the host wraps the child call in a child frame:

```rust
session.begin_child();
let result = child.draw(context, ui).await;
match result {
    Ok(()) => session.finish_child()?,
    Err(error) => {
        session.abort_child()?;
        return Err(error);
    }
}
```

The child cannot close a scope opened by the parent. If it opens scopes and
returns an error, `abort_child` truncates the operation log and the scope stack
back to the parent checkpoint. If it returns success with an unbalanced scope
stack, `finish_child` rolls back and reports `Unbalanced`.

The author-level builder calls are the remaining missing slice. The current
host-side equivalent, which uses only the implemented session API, is:

```rust
use notwig_ext::{UiHostError, UiSession};
use notwig_ext_api::{UiLayout, UiOp, UiPadding};

fn compose_parent_and_child(
    mut session: UiSession,
    parent: notwig_ext_api::UiHandle,
    child_ops: impl IntoIterator<Item = UiOp>,
) -> Result<Vec<UiOp>, UiHostError> {
    session.apply(
        parent,
        UiOp::Begin {
            layout: UiLayout::Column {
                gap: 6.0,
                padding: UiPadding::all(8.0),
            },
        },
    )?;
    session.apply(parent, UiOp::Label { text: "Parent".into() })?;

    session.begin_child();
    for op in child_ops {
        session.apply(parent, op)?;
    }
    session.finish_child()?;

    session.apply(parent, UiOp::End)?;
    session.finish()
}
```

At the layer boundaries, the parent/child call graph is:

```mermaid
sequenceDiagram
  participant Host as Host surface driver
  participant Parent as ParentSurface::draw
  participant Handle as UiSurfaceExtensionHandle
  participant Sched as Host scheduler
  participant Child as ChildSurface::draw
  participant Session as UiSession
  participant Bridge as ui_tree
  participant Renderer as Renderer

  Host->>Parent: draw(context, ui)
  Parent->>Handle: child.draw(context, ui)
  Handle->>Sched: invoke_task(draw, encoded request)
  Sched->>Child: draw(context, ui)
  Child-->>Session: UiOp host imports (pending)
  Sched-->>Parent: child result
  Parent-->>Session: parent UiOps (pending)
  Host->>Session: finish_child / abort_child
  Session->>Bridge: finish() -> Vec<UiOp>
  Bridge->>Renderer: UiNode
  Renderer->>Renderer: measure, place, paint
```

The "pending" labels mark the two missing host pieces: guest builder methods
and `ui_op` host imports. The dotted leaf edge is the compositor boundary for
complex custom painting.

## 5. Host builder algorithm

`UiSession` is a flat operation log plus a layout scope stack and a stack of
child frames. It enforces:

- builder token and generation match;
- per-op validation;
- 16K operation budget;
- 64-level layout nesting;
- child frames cannot close parent scopes;
- unbalanced children and roots are rejected.

```mermaid
stateDiagram-v2
  [*] --> Root
  Root --> ParentScope: apply Begin
  ParentScope --> ParentScope: apply leaf / nested Begin
  ParentScope --> ChildFrame: begin_child
  ChildFrame --> ChildFrame: apply child ops
  ChildFrame --> ParentScope: finish_child (stack == floor)
  ChildFrame --> ParentScope: abort_child (rollback)
  ChildFrame --> ParentScope: finish_child unbalanced (rollback + error)
  ParentScope --> Root: apply End
  Root --> [*]: finish (children/empty stack)
```

Every `apply` runs the same sequence:

```mermaid
flowchart TD
  A[receive UiHandle + UiOp] --> B{token and generation match?}
  B -- no --> E[Stale]
  B -- yes --> C{UiOp::validate}
  C -- invalid --> F[Invalid]
  C -- valid --> D{op budget left?}
  D -- no --> G[Budget]
  D -- yes --> H{Begin / End / leaf}
  H --> I{depth under 64? / scope above floor?}
  I -- no --> J[Depth or Scope]
  I -- yes --> K[append op; update stack]
```

Child frames are stored with a `floor` and a rollback checkpoint. `finish_child`
requires the layout stack to be exactly at the floor; otherwise it truncates both
the op log and the stack. `abort_child` always truncates. `finish` rejects a
session with any open child frame or layout scope.

`UiLayout` also validates its geometry before the op is appended:
`Column`/`Row` have a non-negative finite gap and padding; `Stack` has padding;
scroll scopes carry no gap or padding.

## 6. Operation log to renderer tree

`notwig-ui::ui_tree::tree_from_ops` consumes a validated flat log. Begin/End
delimit nested containers; leaf ops append directly to the current frame.

```mermaid
flowchart TD
  Start[Begin: push Frame layout] --> Loop{next op}
  Loop -->|leaf| Append[append node to top frame]
  Append --> Loop
  Loop -->|Begin| Push[push new Frame]
  Push --> Loop
  Loop -->|End| Pop[pop Frame and build UiNode]
  Pop --> Parent{frame stack empty?}
  Parent -- yes --> Root[append node to root list]
  Parent -- no --> AppendParent[append node to parent children]
  Root --> Loop
  AppendParent --> Loop
  Loop -->|done| Check{stack empty?}
  Check -- no --> Unclosed[UnclosedScope]
  Check -- yes --> RootShape[wrap root list]
```

The root shape and scroll shape are deterministic:

- no root nodes: a zero-sized spacer;
- one root node: that node;
- multiple root nodes: a column;
- scroll with no children: an empty scroll containing a zero-sized spacer;
- scroll with one child: the child;
- scroll with multiple children: an implicit column.

`UiPadding` is mapped edge-for-edge into `notwig_renderer::Padding`. Button ids
survive conversion because they are the future hit-region key.

The converter can still return `UnexpectedEnd` or `UnclosedScope`. A healthy
`UiSession` should make those unreachable; the conversion keeps them as a
defensive boundary between host and app.

## 7. Renderer algorithms

`notwig-renderer` contains a port of egui 0.32's `Layout`, `Region`, and `Placer`
algorithm. It uses `egui` only for font layout and painting primitives. No
`egui::Ui`, widget layout, or host context crosses the extension boundary.

### 7.1 Measure

`UiNode::measure` recursively computes the content size before applying the
node's `SizePolicy`.

```mermaid
flowchart TD
  M[measure node] --> K{kind}
  K -->|Column| C[available width minus padding<br/>children measured with infinite height<br/>sum heights + gaps + padding]
  K -->|Row| R[available height minus padding<br/>children measured with available width<br/>sum widths + gaps + padding]
  K -->|Stack| S[max child size + padding]
  K -->|Scroll| SC[measure content with infinite scroll axis<br/>clamp the viewport axis]
  K -->|Label / Button| T[egui font galley]
  K -->|Spacer| SP[fixed size]
  K -->|GuestEgui| G[zero content]
  C --> P[resolve SizePolicy Auto/Fixed/Fill]
  R --> P
  S --> P
  SC --> P
  T --> P
  SP --> P
  G --> P
```

Text measurement calls `egui::Context::fonts(...).layout(...)`. The resulting
`Galley` is reused during placement and painting, so a label is not measured
again for its paint position.

`SizePolicy` is the final authority: `Auto` returns content size, `Fixed` returns
the requested size, and `Fill` returns the available size on that axis.

### 7.2 Place

Placement walks the tree again with the measured sizes and a stateful layout
cursor. `LayoutUi` wraps the ported `Placer`; `allocate_space` advances the
cursor immediately.

```mermaid
flowchart LR
  R[parent inner rect] --> L[LayoutUi<br/>top-down or left-to-right]
  L --> N[next_space]
  N --> J[justify_and_align]
  J --> C[child rect]
  C --> A[advance_after_rects]
  A --> L
```

- `Column` uses `Layout::top_down(LEFT)`, item spacing `(0, gap)`, and measures
  each child against the column's inner width.
- `Row` uses `Layout::left_to_right(TOP)`, item spacing `(gap, 0)`, and measures
  each child against the row's inner height.
- `Stack` places every child at the inner top-left; later children paint above
  earlier ones.
- `Scroll` measures the content with an infinite scroll axis, stores
  `content_size`, places the child at the scroll viewport's origin, and clips it
  to the viewport. The scroll offset is currently zero; interaction is pending.
- Labels and buttons become `PlacedKind::Label` / `PlacedKind::Button` with their
  galleys and colors. Containers, spacers, separators, and guest leaves become
  their corresponding placed kinds.

`Scene::layout` measures the root once, creates a root rect at the scene origin,
and places the root inside it. `Scene.size` is the measured root size.

### 7.3 Paint

Painting is a recursive walk over the placed scene. Each node paints with a
painter clipped to its `clip_rect`, then paints its children in order.

```mermaid
flowchart TD
  P[paint PlacedNode] --> Clip[Painter::with_clip_rect]
  Clip --> K{PlacedKind}
  K -->|Label| T[painter.galley at rect.min]
  K -->|Button| B[filled rect + stroke + centered galley]
  K -->|Separator| S[line segment]
  K -->|Container / Scroll / Spacer| N[no shape]
  K -->|GuestEgui| G[skip; host composites]
  T --> C[paint children]
  B --> C
  S --> C
  N --> C
  G --> C
```

The renderer never allocates host UI state during paint. It does use egui's
font atlas and painter, so painting follows the host's active egui style and
texture state.

### 7.4 Guest-egui leaves

A `GuestEgui` leaf has a stable key and a fixed size. The renderer does not paint
it; `Scene::guest_leaves` walks the placed tree and yields `(key, rect)`.

```mermaid
sequenceDiagram
  participant Scene
  participant Host
  participant Frame as PanelFrame compositor
  participant Painter as egui Painter

  Scene->>Host: guest_leaves() -> (key, viewport)
  Host->>Frame: render guest key into viewport
  Frame-->>Host: mesh + textures
  Host->>Painter: paint mesh at viewport
```

This reuses the existing guest panel frame transport for complex custom
painting. The host-owned surface compositor and input routing are not wired yet;
the current renderer only exposes the viewport contract.

## 8. Mapping the abstraction to egui

| Extension abstraction | Host representation | egui operation |
| --- | --- | --- |
| `UiLayout::Column` | `UiKind::Column` + top-down cursor | `Layout::top_down`, font galleys, painter |
| `UiLayout::Row` | `UiKind::Row` + left-to-right cursor | `Layout::left_to_right`, font galleys, painter |
| `UiLayout::Stack` | `UiKind::Stack` | place at inner origin, paint in order |
| `UiLayout::ScrollVertical` | `UiKind::Scroll { axis: Vertical }` | measure content, clip child to viewport |
| `UiLayout::ScrollHorizontal` | `UiKind::Scroll { axis: Horizontal }` | measure content, clip child to viewport |
| `UiOp::Label` | `UiKind::Label` | `fonts.layout`, `Painter::galley` |
| `UiOp::Button` | `UiKind::Button` | filled/stroked `Rect`, centered `galley` |
| `UiOp::Separator` | `PlacedKind::Separator` | `Painter::line_segment` |
| `UiOp::Spacer` | `PlacedKind::Spacer` | no paint; consumes layout space |
| `UiOp::GuestEgui` | `PlacedKind::GuestEgui` | host panel-frame compositor |
| `UiPadding` | `notwig_renderer::Padding` | inner rect edges |

The only egui state shared with the renderer is the `egui::Context` used for
font metrics and the `egui::Painter` passed to `Scene::paint`. The extension
never receives either one.

## 9. Limits and errors

| Check | Limit / result |
| --- | --- |
| Operation count | 16K per surface |
| Layout depth | 64 nested scopes |
| Label text | 64 KiB |
| Button id | 1..=256 bytes |
| Button label | 64 KiB |
| Guest-egui key | 1..=256 bytes |
| Surface title / id | 256 bytes |
| Surface data | 64 KiB |
| Geometry | finite; gaps, padding, and sizes non-negative |
| Scope underflow | `UiHostError::Scope` |
| Unbalanced child/root | `UiHostError::Unbalanced` |
| Stale token | `UiHostError::Stale` |
| Tree conversion | `UnexpectedEnd` / `UnclosedScope` |

## 10. Current gaps and integration order

The safe integration order is:

1. Register `EP_NOTWIG_UI_SURFACE` implementations and publish surface
   descriptors.
2. Add native and browser `ui_op` imports backed by `UiSession`.
3. Add guest `UiHandle` builder methods and scope guards.
4. Wrap generated child `draw` calls in `begin_child` / `finish_child` /
   `abort_child` in the host scheduler.
5. Add the app-side `UiSurfaceHost` that builds a session, calls `draw`,
   converts the log, lays out a `Scene`, and paints it.
6. Add input hit-regions for buttons, scroll offsets, and guest-egui leaf input.
7. Add headless render tests for the parent/child example and guest leaves.

Until step 5, the existing guest-egui panels remain the only package-facing UI
path.

## 11. Verification

The current implementation is covered by:

- `notwig-ext/tests/ui_host.rs`: tokens, child frames, rollback, nesting, and
  operation validation;
- `notwig-ext-api/tests/ui_surface.rs`: generated surface trait and context/Cx
  injection;
- `notwig-ui/tests/ui_tree.rs`: nesting, scroll, empty scroll, layout fields,
  and button ids;
- `notwig-renderer/tests/tree_layout.rs`: measure/place, scroll content, paint,
  and guest-leaf discovery.

See also [`Extension System`](19_extension_system.md) for registration and
typed-call mechanics, and [`Task Runtime and Polling ABI`](30_task_runtime.md)
for the scheduler that carries parent/child calls.
