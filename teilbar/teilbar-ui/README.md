# teilbar-ui

`UiBuilder`, no-paint layout, generic egui widgets, the host painter, and
guest-egui panel frames for Teilbar.

## Purpose

`teilbar-ui` is the UI composition layer. It has no dependency on the extension
runtime or any application crate.

## Layers

| Layer | Contents |
| --- | --- |
| `ui_layout` | serializable layout tree, measure/place, scene, text metrics |
| `ui_builder` | immediate-mode builder, input/actions, assets, generic widgets |
| `style` | `SurfaceStyle` fills, strokes, padding, gaps, and minimum sizes |
| `widgets` | generic egui widget implementations built on `UiBuilder` |
| `host` | `UiHost`, host-owned active/focus/scroll/text state, painting |
| `paint` | egui `Renderer`, text reshaping, theme |
| `panel` | guest-egui panel frame wire types, validation, and bridge |

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `widgets` | yes | Generic widget library |
| `panel` | yes | Guest-egui panel frames and bridge |
| `paint` | no | Host painter and `UiHost` |
| `full` | no | All of the above |

Audio-focused visuals such as knobs, faders, meters, and waveforms do not live
here; they belong in the host's own UI crate.

## Host loop

```rust
let mut ui_host = teilbar_ui::UiHost::new(egui_context.clone());
ui_host.show(&egui_context, rect, |builder| {
    // build a UiBuilder tree
    builder
});
```

`UiHost` captures a `UiInput` snapshot, persists host-owned UI state, lays out
the returned builder, and paints the scene.

## License

MIT OR Apache-2.0.
