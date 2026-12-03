# UI Builder

Status: the no-paint layout core, guest `UiBuilder`, child/add composition,
`AppExtension` contract, `update_assets` ABI, and host egui painter are
implemented. The app draws only through `AppExtension::draw` via
`notwig-app::UiHost`. The core app extension composes every application region
from `UiBuilder` regions; there is no full-screen legacy view path. Extension
device panels, audio sub-editors, and bottom panels remain guest-frame leaves
composited into reserved rectangles.

This page describes the current extension UI pipeline. The authoritative design
record is [`plan/UI_BUILDER.md`](../../plan/UI_BUILDER.md).

## 1. Two UI models

| Model | Guest owns | Host receives | Current use |
| --- | --- | --- | --- |
| Guest-egui panel | A private `egui::Context`, widgets, layout, and paint | Validated tessellated meshes, texture deltas, and actions | Extension-owned device panels, audio sub-editors, bottom panels |
| UI builder | A guest-owned layout engine and `UiBuilder` tree | A placed tree with text/style references | All application chrome, editors, windows, and overlays |

The UI builder path exists so the host can paint, theme, and eventually hit-test
a portable layout without receiving per-element messages. The guest never gets
host pointers or an `egui::Ui`.

Complex custom painting remains a guest-egui leaf: the builder reserves a
rectangle and the existing panel-frame compositor paints the guest texture into
it.

## 2. Layers

```mermaid
flowchart TD
  App["AppExtension::draw"]
  Shell["Core shell"]
  Child["Named child draw"]
  Builder["UiBuilder<br/>guest layout state"]
  Core["notwig-ui::ui_layout<br/>measure / place / scene"]
  Fonts["Guest font assets<br/>update_assets"]
  Paint["notwig-app::ui_renderer<br/>egui paint"]
  Egui["egui fonts and Painter"]

  App --> Shell
  Shell -->|ui.child + ui.add| Child
  Child --> Builder
  Builder --> Core
  Fonts --> Builder
  Core -->|placed Scene| Paint
  Paint --> Egui
```

Dependency direction:

- `notwig-ui::ui_layout` is no-paint layout and has no extension or app
  dependency.
- `notwig-ui` also owns `UiBuilder`, the frame input snapshot, immediate-mode
  responses, and the action list.
- `notwig-ext-api` owns the `AppExtension` contract and re-exports the builder;
  the guest engine and font assets are provided by `notwig-ui`.
- `notwig-ext-core` is the built-in core extension and renders its views through
  those contracts.
- `notwig-ext` owns loading, asset delivery, and the extension runtime.
- `notwig-app::ui_renderer` paints a placed scene and does not know extension traits.

## 3. Root app contract

`AppExtension` is registered on `EP_NOTWIG_APP`:

```rust
pub trait AppExtension {
    async fn draw(&self, ui: UiBuilder) -> Result<UiBuilder, ExtensionError>;
}
```

The host creates the initial root `UiBuilder` and invokes only this draw. The
core shell recursively calls extension-owned named draw methods:

```rust
let child = ui.child();
let child = cx.extension(EP_INSPECTOR).draw_inspector(child).await?;
ui.add(child);
```

There is no separate UI extension point and no per-element host import. An
extension can expose multiple named draw methods on its own typed traits, for
example `draw`, `draw_inspector`, or `draw_region`. The shell knows which names
to call.

`Cx` exposes `extension` and `extensions` to resolve typed handles.

## 4. `UiBuilder`

`UiBuilder` is an owned, serializable layout state:

- current cursor/min rect/max rect;
- layout and spacing;
- placed child nodes;
- the frame input snapshot and recorded actions;
- stable button IDs and guest-leaf keys;
- the tree returned to the parent.

`child()` clones the parent input snapshot so every child draw sees the same
frame. `add(child)` appends the child's actions to the parent. Widgets are
immediate-mode: `if ui.button("Play").pressed() { ... }`.

It does not carry font bytes, galleys, meshes, or textures.

Layout-affecting primitives (`shape`, `rect_filled`, `rect_stroke`, `line`,
`circle`, `image`) advance the layout cursor. Decorative variants prefixed with
`paint_` append an overlay at the current cursor without consuming layout space;
use them for backgrounds, borders, and grid lines. `set_min_size` expands a
builder's returned size without moving its content, which keeps fixed shell
regions from growing or shifting as their contents change.

The host persists `active_id` and `focus_id` in `AppUiState` between frames.
A press records the pressed widget as active, a release clears it, and focus
requests are applied on the next frame. This is what makes drag capture, text
editing, and click semantics work across frames.

Core widgets mirror egui's visual contract: body text is 12.5 pt, buttons use
12 pt text with an 8x4 margin and a 24 pt minimum height, checkboxes use a
14 pt box in a 24 pt row, and horizontal sliders use a 24 pt interaction height
with an 8 pt rail and a circular handle. Button nodes carry hovered/active state
so the renderer can use the same inactive, hover, and active colors as the
legacy egui theme.

For a visual comparison of the two models, run:

```sh
cargo run -p notwig-app --example ui_builder_showcase
```

### Building children

```rust
let mut ui = UiBuilder::new(root_rect, input);

let mut column = ui.column(6.0, Padding::same(8.0));
column.label("Parent");

let child = column.child();
let child = cx.extension(EP_CHILD).draw(child).await?;
column.add(child);

ui.add(column);
```

Nested containers return child builders instead of taking closures. This keeps
`await` legal: column/row/stack contents are built on a normal owned builder,
then merged with `ui.add(...)`.

`column()`, `row()`, and `stack()` create container child builders. The caller
fills them, then merges them with `add()`. No closure is used, so nested child
draws can await extension calls.

`child()` snapshots the child frame from the parent's current layout point:
inherited layout, max rect, spacing, style/theme references, and clip. The
parent builder is not moved.

`add(child)` appends the returned child at the parent cursor and advances the
parent by the child's returned size. A child larger than its frame expands the
parent's min/max rect.

This mirrors egui `scope`:

1. create a child UI with its own placer and max rect;
2. run the child;
3. advance the parent by `child.min_rect()`.

No separate measurement pass is needed.

```mermaid
sequenceDiagram
  participant Parent
  participant Child as Child extension
  participant Builder as UiBuilder
  participant Layout as Layout core

  Parent->>Builder: ui.child()
  Builder-->>Parent: constrained child builder
  Parent->>Child: draw(child)
  Child->>Layout: labels/scopes/child()
  Child-->>Parent: returned builder + size
  Parent->>Builder: ui.add(child)
  Builder->>Layout: advance parent by child size
```

A child can resize the parent through its returned size, but cannot mutate the
parent's existing cursor, siblings, or layout stack. That is the same contract
as an egui child scope.

### Errors

Named draws return `Result<UiBuilder, ExtensionError>`. A child error discards
only the child builder; the parent builder remains valid. A root app error aborts
the frame.

## 5. Guest layout engine

The guest layout engine is a reusable object inside the extension runtime. It:

- stores host fonts, theme, scale, and an asset version;
- implements the layout core's `TextMeasurer` using egui font shaping;
- is reused across frames and named draws.

The host calls the generated ABI method:

```text
notwig_ext_update_assets(bytes)
```

The payload is `UiAssets`:

- `fonts`: font bytes and collection index;
- `families`: ordered font names per family;
- `theme`: host theme snapshot;
- `pixels_per_point`: display scale;
- `version`: asset version.

The guest decodes the assets, rebuilds its `FontDefinitions`, and updates its
egui context. The host calls this after loading an extension and again only when
the asset version changes.

Guest text measurement and host paint both use the same font data. The guest
decides layout; the host re-shapes text from the returned text, font family,
size, wrap width, and color when painting. No glyph geometry is serialized.

## 6. Layout core

`notwig_ui::ui_layout` contains a port of egui 0.32's `Layout`, `Region`, and
`Placer`, plus a serializable visual tree:

- `UiNode` / `UiKind`;
- `PlacedNode` / `PlacedKind`;
- `Scene`;
- `TextMeasurer`;
- `UiColor`, `UiFont`, and `UiTextStyle`.

### Measure

`UiNode::measure` computes content size before applying the node's `SizePolicy`.

```mermaid
flowchart TD
  M[measure node] --> K{kind}
  K -->|Column| C[available width minus padding<br/>children measured with infinite height<br/>sum heights + gaps + padding]
  K -->|Row| R[available height minus padding<br/>children measured with available width<br/>sum widths + gaps + padding]
  K -->|Stack| S[max child size + padding]
  K -->|Scroll| SC[measure content with infinite scroll axis<br/>clamp viewport axis]
  K -->|Label / Button| T[TextMeasurer]
  K -->|Spacer / GuestEgui| F[fixed size]
  C --> P[resolve Auto/Fixed/Fill]
  R --> P
  S --> P
  SC --> P
  T --> P
  F --> P
```

### Place

Placement walks the tree with a measured cursor. `LayoutUi` wraps the ported
`Placer`; `allocate_space` moves the cursor immediately.

```mermaid
flowchart LR
  R[parent inner rect] --> L[LayoutUi]
  L --> N[next_space]
  N --> J[justify_and_align]
  J --> C[child rect]
  C --> A[advance_after_rects]
  A --> L
```

Column uses top-down placement with `(0, gap)` spacing. Row uses left-to-right
with `(gap, 0)`, optionally centering children vertically. Stack places children
at the inner origin. Grid measures uniform columns and rows from egui's minimum
cell size, left-aligns cells, and centers them vertically. Scroll measures
content with an infinite scroll axis, applies a persisted offset, and clips the
child to the viewport.

## 7. Host paint

`notwig_app::ui_renderer::Renderer` implements `TextMeasurer` using the host
`egui::Context` and paints a placed scene:

```rust
let scene = renderer.layout(&ui.finish(), available);
renderer.paint(&scene, painter);
```

Painting is recursive and clipped per node:

```mermaid
flowchart TD
  P[paint PlacedNode] --> Clip[Painter::with_clip_rect]
  Clip --> K{PlacedKind}
  K -->|Label| T[font-shape text, painter.galley]
  K -->|TextEdit| E[frame, selection rects, cursor, galley]
  K -->|Button| B[shared fill+stroke rect, centered galley]
  K -->|Separator| S[line segment]
  K -->|Container/Scroll/Spacer| N[no shape]
  K -->|GuestEgui| G[skip; host composites]
  T --> C[paint children]
  B --> C
  S --> C
  N --> C
  G --> C
```

The renderer never uses `egui::Ui` layout or widget logic. egui provides font
metrics and the painter only.

Guest-egui leaves are skipped during paint. `Scene::guest_leaves()` yields
`(key, rect)` so the host can composite an existing panel frame into that
viewport.

Filled and stroked rectangles are emitted as one `RectShape`. Drawing fill and
stroke as separate shapes feathers them independently and produces visible
corner differences; a single shape is required for egui-identical corners.
Overlays (windows, popups, option lists) are positioned in root coordinates and
are clipped only by the root clip rect, so a popup opened inside a narrow column
can still cover the whole window.

### Text editing

`UiInput` carries the platform text events, arrow/home/end/delete keys, clipboard
copy/cut/paste, and per-widget `TextState` (`cursor` and selection `anchor`, in
character indices). `widgets::text_edit` owns the editing operations: selection
replacement, character-wise cursor movement, backspace/delete, home/end,
select-all, copy/cut/paste, and Enter-to-commit for single-line fields. The host
persists `ui_text_states` alongside pointer capture and focus, and applies
clipboard writes through `Context::copy_text`.

`PlacedKind::TextEdit` carries the final text, cursor, anchor, focus state,
hint, password flag, row count, and wrap width. The renderer draws the frame,
per-row selection rectangles from the laid-out galley, the cursor line, muted
hint text, and masked password glyphs. This keeps text geometry in the host font
engine and avoids serializing glyphs.

`text_edit_rows` and `text_edit_char_limit` mirror egui's visible-row sizing
and character limit. Multi-line height uses epaint's 1.3x line-height rule so it
matches egui's `desired_rows`.

### Theme parity

`notwig_ui::palette` is the single color source. The builder `Theme` default,
the renderer `Theme` default, and `notwig-ext-core`'s egui visuals all derive
from it, so reference egui widgets and builder widgets use identical fills,
strokes, selection colors, corner radii, and text colors.

### Composed containers

`widgets` provides group frames, areas, side/top/central panels, scroll areas,
grids, menu buttons, popups, tooltips, and modals on top of the layout core.
Area and popup rectangles are root coordinates; group frames mirror egui's
inner margin plus stroke inset.

### Widget metadata

`UiBuilder` records `WidgetInfo` (id, type, label, enabled, selected) for every
interactive widget and exposes it after a frame. `UiBuilder::focusables` lists
interactive ids in build order; the host uses it for Tab/Shift+Tab traversal.
Keyboard activation (Enter/Space) and slider arrow editing are handled by the
builder so packages do not duplicate key logic.

## 8. Parity verification

Two test layers guard parity:

- `crates/notwig-app/tests/ui_parity.rs` compares widget rectangles with the
  corresponding egui widgets at the same font scale and style.
- `crates/notwig-app/tests/ui_pixels.rs` runs egui and `UiBuilder` into separate
  frames, tessellates both, and rasterizes the meshes with a small software
  rasterizer (font atlas sampling included). It asserts byte-identical pixels
  for labels, buttons, checkboxes, radio buttons, progress bars, selectable
  labels, and sliders.

The showcase lives in `notwig_app::ui_showcase` so the same functions drive the
example binary and can be reused by parity tests.

## 9. Current gaps

- Application feature parity work continues for the full settings pages,
  automation-lane creation from the arranger menu, audio gain/fade editing,
  device drag-and-drop, and extension index management. These are product gaps, not
  legacy UI paths. The migration audit lives in
  [`plan/BROKEN_APP.md`](../../plan/BROKEN_APP.md).
- `UiBuilder` carries input, actions, focus traversal, widget metadata, and
  persisted scroll/text state. Arranger tracks and clips expose context menus;
  bottom editor panels are resizable. Richer device drag and editor clipboard
  gestures remain.
- Guest-frame leaves are the supported mechanism for extension-owned device
  panels, audio sub-editors, and bottom panels. The builder reserves their
  rectangles and the host composites the returned frames.
- All application views in `notwig-ext-core` use `UiBuilder`; the crate contains
  no `egui::Ui` view code.
- `notwig-app` contains no `egui::Ui`, `Window`, `Modal`, or `Area` view code.
  Recovery dialogs are builder windows; native plugin editors are platform
  windows owned by the engine.
- `AppUiState` is host-owned region state, not a draw entrypoint.

See [`Extension System`](19_extension_system.md) and
[`Task Runtime and Polling ABI`](30_task_runtime.md) for the surrounding
contracts.
