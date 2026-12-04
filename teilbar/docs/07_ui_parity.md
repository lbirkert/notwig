# UiBuilder parity with `egui::Ui`

`UiBuilder` targets feature parity with `egui::Ui` for a host-owned,
serializable, no-pointer UI tree. The mapping is intentionally not
type-identical:

| egui | Teilbar |
| --- | --- |
| `egui::Ui` | `UiBuilder` |
| `egui::Id` | `String` widget ids |
| `egui::Style` / `Visuals` | `UiStyle.egui_style` (the real `egui::Style`) |
| `egui::Painter` | `UiPainter`, `UiBuilder::paint_*` |
| closure scopes (`vertical`, `horizontal`, `group`, `scope`, ...) | `ui_scope!(ui.<container>(...), { ... })` |
| `Ui::add(widget)` | dedicated `UiBuilder` widget methods |
| `Context`, `Memory`, `Data`, fonts, layers | host-owned; not part of a serialized builder |

## Supported surface

### Style and theme

- `style`, `style_mut`, `set_style`, `reset_style`
- `egui_style`, `egui_style_mut`, `set_egui_style`
- `theme`, `set_theme` (legacy application surface palette)
- `enabled`, `set_enabled`, `disable`
- `visible`, `set_visible`, `set_invisible`
- `opacity`, `set_opacity`, `multiply_opacity`
- `wrap_text`, `set_wrap_text`, `wrap_mode`, `set_wrap_mode`
- `text_valign`, `set_text_valign`
- `visuals`, `visuals_mut`
- `spacing`, `spacing_mut`, `set_spacing`
- `text_style_height`, `set_row_height`

`UiStyle` carries the real `egui::Style` as `egui_style`. That makes egui’s
default dark theme, light theme, custom visuals, spacing, text styles,
interaction radii, and widget visuals available directly:

```rust
let mut style = egui::Style::default();
style.visuals = egui::Visuals::light();
ui.set_egui_style(style);
```

`Theme` remains only as the application-owned surface palette used by
`SurfaceStyle`; widget drawing reads `egui_style`.

`TextWrapMode::Truncate` currently behaves like `Wrap`; the layout engine does
not clip text to an ellipsis yet. `visuals_mut` edits the visuals in place and
does not rebuild the derived text styles; use `set_egui_style` for that.

## Port status

The egui-style port is staged. These widgets already use egui’s default
geometry and visuals and have size-parity tests against `egui::Ui`:

- `label`
- `button`, `button_with_id`, `button_with_style`,
  `button_selectable_with_id`
- `separator`
- `progress_bar`
- `spinner`

The remaining widgets still use the legacy hand-drawn surface layer and are
being ported one at a time. Their APIs are in place, but their exact visuals
are not yet egui-identical.

### Sizing and layout queries

- `min_size`, `max_rect`, `min_rect`, `size`, `available_size`
- `available_rect_before_wrap`, `available_size_before_wrap`
- `available_width`, `available_height`
- `set_width`, `set_height`
- `set_min_width`, `set_min_height`, `set_max_width`, `set_max_height`
- `set_min_size`, `set_max_size`
- `set_width_range`, `set_height_range`
- `shrink_width_to_current`, `shrink_height_to_current`
- `expand_to_include_rect`, `expand_to_include_x`, `expand_to_include_y`
- `next_widget_position`, `advance_cursor_after_rect`, `end_row`
- `clip_rect`, `set_clip_rect`, `shrink_clip_rect`
- `is_rect_visible`, `rect_contains_pointer`, `ui_contains_pointer`
- `is_sizing_pass`, `set_sizing_pass`

### Containers and allocation

- `column`, `row`, `vertical`, `horizontal`
- `horizontal_centered`, `horizontal_top`, `horizontal_wrapped`
- `right_to_left`, `bottom_up`
- `vertical_centered`, `vertical_centered_justified`
- `centered`, `centered_and_justified`, `indent`
- `grid`, `columns`, `columns_const`, `stack`
- `group`, `child`, `child_sized`, `child_at`, `child_ui`
- `child_with_layout`, `allocate_ui`, `allocate_new_ui`,
  `allocate_ui_at_rect`, `allocate_ui_with_layout`
- `allocate_space`, `allocate_exact_size`, `allocate_at_least`,
  `allocate_response`, `allocate_rect`, `allocate_painter`
- `interact`, `interact_with_sense`, `interact_bg`
- `close`, `close_menu`, `should_close`, `will_parent_close`

The closure-based egui scopes use the `ui_scope!` macro:

```rust
ui_scope!(ui.horizontal_wrapped(6.0, Padding::ZERO), {
    ui.label("one");
    ui.label("two");
});
```

### Interaction

- `Response`: `pressed`, `released`, `clicked`, `clicked_by`,
  `secondary_clicked`, `middle_clicked`, `double_clicked`,
  `double_clicked_by`, `drag_started`, `drag_started_by`, `dragged`,
  `drag_stopped`, `drag_stopped_by`, `drag_delta`, `hovered`, `hover_pos`,
  `focused`, `has_focus`, `gained_focus`, `lost_focus`, `changed`,
  `pointer_button_down_on`, `interact_pointer_pos`, `enabled`, `sense`,
  `contains_pointer`
- `Sense`: `HOVER`, `CLICK`, `DRAG`, `CLICK_AND_DRAG`,
  `FOCUSABLE_NONINTERACTIVE`
- `PointerButton`: `Primary`, `Secondary`, `Middle`, `Extra1`, `Extra2`
- `drag_angle`, `drag_angle_tau`

`UiInput` carries per-button state in addition to the primary-button aliases.

### Widgets

Text and labels: `heading`, `label`, `label_with_style`, `small`, `strong`,
`weak`, `code`, `monospace`, `colored_label`, `hyperlink`, `link`,
`hyperlink_to`.

Buttons and toggles: `button`, `button_with_id`, `button_with_style`,
`small_button`, `button_selectable_with_id`, `checkbox`, `radio`,
`radio_button`, `radio_value`, `selectable_label`, `selectable_value`,
`toggle_value`, `switch`, `resize_handle`.

Values: `slider`, `pan_slider`, `vertical_slider`, `fader`, `drag_value`,
`knob`, `progress_bar`, `spinner`.

Text editing: `text_edit_singleline`, `text_edit_multiline`,
`text_edit_sized`, `text_edit_hint`, `text_edit_password`,
`text_edit_char_limit`, `code_editor`.

Selection and disclosure: `combo_box`, `collapsing`, `collapsing_header`,
`menu_button`, `scroll_area`, `color_edit_button`,
`color_edit_button_rgb`, `color_edit_button_rgba_unmultiplied`,
`color_edit_button_rgba_premultiplied`, `color_edit_button_srgba`,
`color_edit_button_srgba_unmultiplied`, `color_edit_button_srgba_premultiplied`,
`color_edit_button_srgb`, `color_edit_button_hsva`, `image_button`.

### Painting

`UiBuilder` exposes non-layout painting directly:

- `shape`, `paint_shape`, `paint_shape_at`
- `rect_filled`, `rect_stroke`, `rect` (via `paint_rect`)
- `line`, `paint_line`, `line_segment`, `hline`, `vline`
- `circle`, `circle_filled`, `circle_stroke`
- `image`, `paint_image`
- `text`, `paint_text`
- `arrow`

`UiPainter` provides the same primitives behind `ui.painter()` and
`ui.painter_at(rect)` with egui-like method names.

### Ids and response

- `auto_id_with`, `make_persistent_id`, `unique_id`, `next_auto_id`,
  `skip_ahead_auto_ids`
- `response` for the whole builder

## Deliberately host-owned

These egui methods depend on egui's context, memory, or layer stack and are not
part of the serialized builder:

`ctx`, `input`/`input_mut` (host input snapshot instead), `data`, `data_mut`,
`memory`, `memory_mut`, `fonts`, `output`, `output_mut`, `pixels_per_point`,
`layer_id`, `with_layer_id`, `with_visual_transform`, `visuals`,
`visuals_mut`, `debug_paint_cursor`.

## Widget-trait methods

egui's `add`, `add_enabled`, `add_visible`, `add_sized`, `place`, and `put`
accept `impl Widget`. Teilbar widgets are `UiBuilder` methods instead; use the
corresponding method and `set_enabled` / `set_visible` on the builder.

## Remaining host work

Drag-and-drop (`dnd_drag_source`, `dnd_drop_zone`), scroll-to requests,
animated scroll helpers, and image-menu buttons are not yet exposed. They need
host-side state or additional action types. `UiBuilder` remains a serializable
subset, not a pointer into an egui frame.