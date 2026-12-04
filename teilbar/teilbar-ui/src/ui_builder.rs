//! Guest-owned immediate-mode UI builder.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use egui::emath::{Align, Pos2, Rect, Vec2};
use egui::{Color32, FontFamily, FontId};
use serde::{Deserialize, Serialize};

use crate::style::SurfaceStyle;
use crate::ui_layout::{
    Axis, Layout, LayoutUi, Padding, PlacedNode, Scene, SizePolicy, Spacing, TextMeasurer, UiColor,
    UiFont, UiFontFamily, UiKind, UiNode, UiShape, UiTextStyle,
};

/// Host theme colors made available to the guest layout engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theme {
    /// Primary accent color.
    pub accent: UiColor,
    /// Dimmed accent for inactive highlights.
    pub accent_dim: UiColor,
    /// Playhead and transport marker.
    pub playhead: UiColor,
    /// Base panel background.
    pub panel: UiColor,
    /// Raised panel and widget background.
    pub panel_light: UiColor,
    /// Timeline lane background.
    pub lane: UiColor,
    /// Deep input/editor background.
    pub extreme_bg: UiColor,
    /// Primary grid line.
    pub grid: UiColor,
    /// Emphasized grid line and hover background.
    pub grid_strong: UiColor,
    /// Primary text.
    pub text: UiColor,
    /// Secondary and disabled text.
    pub text_muted: UiColor,
    /// Selection fill.
    pub selection: UiColor,
    /// Audio clip fill.
    pub clip_audio: UiColor,
    /// MIDI clip fill.
    pub clip_midi: UiColor,
    /// Window title bar fill.
    pub app_bar: UiColor,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            accent: from_palette(crate::palette::ACCENT),
            accent_dim: from_palette(crate::palette::ACCENT_DIM),
            playhead: from_palette(crate::palette::PLAYHEAD),
            panel: from_palette(crate::palette::PANEL),
            panel_light: from_palette(crate::palette::PANEL_LIGHT),
            lane: from_palette(crate::palette::LANE),
            extreme_bg: from_palette(crate::palette::EXTREME_BG),
            grid: from_palette(crate::palette::GRID),
            grid_strong: from_palette(crate::palette::GRID_STRONG),
            text: from_palette(crate::palette::TEXT_PRIMARY),
            text_muted: from_palette(crate::palette::TEXT_MUTED),
            selection: from_palette(crate::palette::SELECTION),
            clip_audio: from_palette(crate::palette::CLIP_AUDIO),
            clip_midi: from_palette(crate::palette::CLIP_MIDI),
            app_bar: from_palette(crate::palette::APP_BAR),
        }
    }
}

fn from_palette(color: egui::Color32) -> UiColor {
    UiColor::rgb(color.r(), color.g(), color.b())
}

/// Persistent cursor and selection state for one text input.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextState {
    /// Cursor byte offset.
    pub cursor: usize,
    /// Selection anchor byte offset, if a selection is active.
    pub anchor: Option<usize>,
}

/// Host-provided input snapshot for one UI frame.
///
/// The host creates this from its platform input and stores it on the root
/// [`UiBuilder`]. `child()` clones it so every child draw observes the same
/// frame input.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiInput {
    /// Latest pointer position, in points.
    pub pointer_pos: Option<Pos2>,
    /// Whether a pointer button is held.
    pub pointer_down: bool,
    /// Whether a pointer button went down this frame.
    pub pointer_pressed: bool,
    /// Whether a pointer button went up this frame.
    pub pointer_released: bool,
    /// Whether the primary pointer button was double-clicked this frame.
    pub pointer_double_clicked: bool,
    /// Pointer movement this frame, in points.
    pub pointer_delta: Vec2,
    /// Scroll wheel movement this frame.
    pub scroll_delta: Vec2,
    /// Widget id currently captured by a drag, if any.
    pub active_id: Option<String>,
    /// Widget id currently holding keyboard focus, if any.
    pub focus_id: Option<String>,
    /// Seconds since the previous frame.
    pub time: f64,
    /// Text typed this frame.
    pub text: String,
    /// Backspace pressed this frame.
    pub key_backspace: bool,
    /// Enter pressed this frame.
    pub key_enter: bool,
    /// Escape pressed this frame.
    pub key_escape: bool,
    /// Tab pressed this frame.
    pub key_tab: bool,
    /// Arrow up pressed this frame.
    pub key_up: bool,
    /// Arrow down pressed this frame.
    pub key_down: bool,
    /// Arrow left pressed this frame.
    pub key_left: bool,
    /// Arrow right pressed this frame.
    pub key_right: bool,
    /// Home pressed this frame.
    pub key_home: bool,
    /// End pressed this frame.
    pub key_end: bool,
    /// Delete pressed this frame.
    pub key_delete: bool,
    /// Command/control + A pressed this frame.
    pub key_select_all: bool,
    /// Space pressed this frame.
    pub key_space: bool,
    /// Per-widget text editing state, keyed by widget id.
    pub text_states: BTreeMap<String, TextState>,
    /// Measured content height of scroll areas, keyed by widget id.
    pub scroll_metrics: BTreeMap<String, f32>,
    /// Clipboard paste payload for this frame, if any.
    pub clipboard_paste: Option<String>,
    /// Whether a copy shortcut was pressed this frame.
    pub clipboard_copy: bool,
    /// Whether a cut shortcut was pressed this frame.
    pub clipboard_cut: bool,
    /// Shift modifier state.
    pub shift: bool,
    /// Control modifier state.
    pub ctrl: bool,
    /// Alt/Option modifier state.
    pub alt: bool,
    /// Command/Super modifier state.
    pub command: bool,
}

/// Widget kind used for accessibility metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetType {
    /// A push button.
    #[default]
    Button,
    /// A checkbox.
    Checkbox,
    /// A radio button.
    RadioButton,
    /// A slider.
    Slider,
    /// A text input.
    TextEdit,
    /// A window.
    Window,
    /// Any other interactive widget.
    Other,
}

/// Accessibility metadata for one interactive widget.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WidgetInfo {
    /// Stable widget id.
    pub id: String,
    /// Kind of widget.
    pub widget_type: WidgetType,
    /// Visible label, if any.
    pub label: Option<String>,
    /// Whether the widget accepts input.
    pub enabled: bool,
    /// Selection state for toggles and tabs.
    pub selected: Option<bool>,
}

/// Renderer-neutral cursor request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiCursor {
    /// The platform default cursor.
    #[default]
    Default,
    /// A pointing hand.
    PointingHand,
    /// Horizontal resize.
    ResizeHorizontal,
    /// Vertical resize.
    ResizeVertical,
    /// Text insertion cursor.
    Text,
    /// Open hand.
    Grab,
    /// Closed hand.
    Grabbing,
}

/// One action produced during a frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiAction {
    /// Stable widget id that produced the action.
    pub id: String,
}

/// Immediate-mode interaction result for one widget.
#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    /// Stable widget id.
    pub id: String,
    /// Widget rectangle in points.
    pub rect: Rect,
    /// Whether the pointer is over the widget.
    pub hovered: bool,
    /// Whether the widget was pressed this frame.
    pub pressed: bool,
    /// Whether the pointer was released over the widget this frame.
    pub released: bool,
    /// Whether the widget was clicked this frame.
    pub clicked: bool,
    /// Whether a drag started on the widget this frame.
    pub drag_started: bool,
    /// Whether the widget is being dragged.
    pub dragged: bool,
    /// Whether a drag ended this frame.
    pub drag_stopped: bool,
    /// Whether the widget has keyboard focus.
    pub focused: bool,
    /// Pointer movement while dragging.
    pub drag_delta: Vec2,
}

impl Response {
    /// Returns whether the widget was pressed this frame.
    #[must_use]
    pub fn pressed(&self) -> bool {
        self.pressed
    }

    /// Returns whether the widget was released this frame.
    #[must_use]
    pub fn released(&self) -> bool {
        self.released
    }

    /// Returns whether the widget was clicked this frame.
    #[must_use]
    pub fn clicked(&self) -> bool {
        self.clicked
    }

    /// Returns whether a drag started this frame.
    #[must_use]
    pub fn drag_started(&self) -> bool {
        self.drag_started
    }

    /// Returns whether a drag ended this frame.
    #[must_use]
    pub fn drag_stopped(&self) -> bool {
        self.drag_stopped
    }

    /// Returns whether the widget has keyboard focus.
    #[must_use]
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Returns whether the pointer is over the widget.
    #[must_use]
    pub fn hovered(&self) -> bool {
        self.hovered
    }

    /// Returns whether the widget is being dragged.
    #[must_use]
    pub fn dragged(&self) -> bool {
        self.dragged
    }

    /// Returns the pointer movement while dragging.
    #[must_use]
    pub fn drag_delta(&self) -> Vec2 {
        self.drag_delta
    }

    /// Returns the widget id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

static ENGINE: OnceLock<Mutex<GuestLayoutEngine>> = OnceLock::new();

fn with_engine<R>(f: impl FnOnce(&GuestLayoutEngine) -> R) -> R {
    let engine = ENGINE.get_or_init(|| Mutex::new(GuestLayoutEngine::new()));
    let engine = engine
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(&engine)
}

struct GuestLayoutEngine {
    context: egui::Context,
    assets_version: Option<u64>,
}

impl GuestLayoutEngine {
    fn new() -> Self {
        Self {
            context: egui::Context::default(),
            assets_version: None,
        }
    }
}

impl TextMeasurer for GuestLayoutEngine {
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2 {
        let family = match &font.family {
            UiFontFamily::Monospace => FontFamily::Monospace,
            UiFontFamily::Name(name) if self.assets_version.is_some() => {
                FontFamily::Name(Arc::from(name.as_str()))
            }
            UiFontFamily::Proportional | UiFontFamily::Name(_) => FontFamily::Proportional,
        };
        let font_id = FontId::new(font.size, family);
        self.context
            .fonts(|fonts| fonts.layout(text.to_owned(), font_id, Color32::WHITE, wrap_width))
            .size()
    }
}

/// One font asset supplied by the host after extension load.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiFontAsset {
    /// Font name used by the family map.
    pub name: String,
    /// Font bytes.
    pub data: Vec<u8>,
    /// Font collection index.
    #[serde(default)]
    pub index: u32,
}

/// One egui font family mapping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiFontFamilyAsset {
    /// Family name, such as `Proportional` or `Monospace`.
    pub name: String,
    /// Ordered font names.
    pub fonts: Vec<String>,
}

/// Host assets cached by the guest layout engine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiAssets {
    /// Asset version; redundant updates with the same version are ignored.
    pub version: u64,
    /// Host display scale.
    pub pixels_per_point: f32,
    /// Host theme colors.
    pub theme: Theme,
    /// Host font data.
    #[serde(default)]
    pub fonts: Vec<UiFontAsset>,
    /// Host font family mappings.
    #[serde(default)]
    pub families: Vec<UiFontFamilyAsset>,
}

impl GuestLayoutEngine {
    fn update_assets(&mut self, assets: &UiAssets) {
        if self.assets_version == Some(assets.version) {
            return;
        }
        let mut definitions = egui::FontDefinitions::default();
        for font in &assets.fonts {
            definitions.font_data.insert(
                font.name.clone(),
                egui::FontData::from_owned(font.data.clone()).into(),
            );
        }
        if !assets.families.is_empty() {
            definitions.families.clear();
            for family in &assets.families {
                let family_name = match family.name.as_str() {
                    "Monospace" => FontFamily::Monospace,
                    "Proportional" => FontFamily::Proportional,
                    name => FontFamily::Name(Arc::from(name)),
                };
                definitions
                    .families
                    .insert(family_name, family.fonts.clone());
            }
        }
        self.context.set_fonts(definitions);
        self.context.set_pixels_per_point(assets.pixels_per_point);
        // `Context::set_fonts` only takes effect on the next pass. The guest
        // layout engine measures outside a normal host frame, so run one empty
        // pass here to rebuild the font atlas with the host assets.
        let _ = self.context.run(egui::RawInput::default(), |_| {});
        self.assets_version = Some(assets.version);
    }
}

/// Lays out a finished node tree using the shared guest text metrics.
#[must_use]
pub fn layout_scene(root: &UiNode, available: Vec2) -> Scene {
    with_engine(|engine| Scene::layout(root, available, engine))
}

/// Builds default host assets from egui's bundled fonts.
#[must_use]
pub fn default_assets(pixels_per_point: f32) -> UiAssets {
    let definitions = egui::FontDefinitions::default();
    let fonts = definitions
        .font_data
        .iter()
        .map(|(name, data)| UiFontAsset {
            name: name.clone(),
            data: data.font.as_ref().to_vec(),
            index: data.index,
        })
        .collect();
    let families = definitions
        .families
        .iter()
        .map(|(family, fonts)| UiFontFamilyAsset {
            name: match family {
                FontFamily::Proportional => "Proportional".to_owned(),
                FontFamily::Monospace => "Monospace".to_owned(),
                FontFamily::Name(name) => name.to_string(),
            },
            fonts: fonts.clone(),
        })
        .collect();
    UiAssets {
        version: (pixels_per_point.max(0.0) * 1000.0).round() as u64 + 1,
        pixels_per_point,
        theme: Theme::default(),
        fonts,
        families,
    }
}

/// Updates the guest layout engine with host font/theme assets.
pub fn update_assets(assets: UiAssets) {
    let engine = ENGINE.get_or_init(|| Mutex::new(GuestLayoutEngine::new()));
    let mut engine = engine
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    engine.update_assets(&assets);
}

/// An owned guest UI builder.
///
/// A builder is created by the parent for a child draw, moved to the child, and
/// returned. `child()` seeds a child frame; `add()` merges a returned child at
/// the current cursor and advances the parent by the child's size.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiBuilder {
    nodes: Vec<UiNode>,
    layout: LayoutUi,
    clip_rect: Rect,
    id: u64,
    container: ContainerKind,
    input: UiInput,
    actions: Vec<UiAction>,
    overlays: Vec<UiNode>,
    paint_nodes: Vec<UiNode>,
    cursor: Option<UiCursor>,
    focus_request: Option<String>,
    focusables: Vec<String>,
    widget_infos: Vec<WidgetInfo>,
    clipboard_write: Option<String>,
    min_size: Option<Vec2>,
    surface: Option<SurfaceStyle>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum ContainerKind {
    #[default]
    None,
    Column {
        gap: f32,
        padding: Padding,
    },
    Row {
        gap: f32,
        padding: Padding,
        centered: bool,
    },
    Stack {
        padding: Padding,
    },
    Grid {
        columns: usize,
        spacing: Vec2,
    },
}

impl ContainerKind {
    fn padding(self) -> Padding {
        match self {
            Self::None | Self::Grid { .. } => Padding::ZERO,
            Self::Column { padding, .. } | Self::Row { padding, .. } | Self::Stack { padding } => {
                padding
            }
        }
    }
}

impl UiBuilder {
    /// Creates a root builder using the default vertical layout.
    #[must_use]
    pub fn new(max_rect: Rect, input: UiInput) -> Self {
        Self::with_layout(
            max_rect,
            Layout::top_down(Align::LEFT),
            Spacing::default(),
            input,
        )
    }

    /// Creates a builder with an explicit layout and spacing.
    #[must_use]
    pub fn with_layout(max_rect: Rect, layout: Layout, spacing: Spacing, input: UiInput) -> Self {
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, layout, spacing),
            clip_rect: max_rect,
            id: 0,
            container: ContainerKind::None,
            input,
            actions: Vec::new(),
            overlays: Vec::new(),
            paint_nodes: Vec::new(),
            cursor: None,
            focus_request: None,
            focusables: Vec::new(),
            widget_infos: Vec::new(),
            clipboard_write: None,
            min_size: None,
            surface: None,
        }
    }

    /// Returns the frame input.
    #[must_use]
    pub fn input(&self) -> &UiInput {
        &self.input
    }

    /// Returns the frame input mutably.
    pub fn input_mut(&mut self) -> &mut UiInput {
        &mut self.input
    }

    /// Returns the actions recorded so far.
    #[must_use]
    pub fn actions(&self) -> &[UiAction] {
        &self.actions
    }

    /// Returns interactive ids in build order for focus traversal.
    #[must_use]
    pub fn focusables(&self) -> &[String] {
        &self.focusables
    }

    /// Returns accessibility metadata recorded this frame.
    #[must_use]
    pub fn widget_infos(&self) -> &[WidgetInfo] {
        &self.widget_infos
    }

    /// Records accessibility metadata for one widget.
    pub fn record_widget_info(&mut self, info: WidgetInfo) {
        self.widget_infos.push(info);
    }

    /// Takes the actions recorded so far.
    #[must_use]
    pub fn take_actions(&mut self) -> Vec<UiAction> {
        std::mem::take(&mut self.actions)
    }

    /// Records one action.
    pub fn push_action(&mut self, action: UiAction) {
        self.actions.push(action);
    }

    /// Returns the requested cursor, if any.
    #[must_use]
    pub fn cursor(&self) -> Option<UiCursor> {
        self.cursor
    }

    /// Takes the requested cursor, if any.
    pub fn take_cursor(&mut self) -> Option<UiCursor> {
        self.cursor.take()
    }

    /// Requests a cursor for this frame.
    pub fn set_cursor_icon(&mut self, cursor: UiCursor) {
        self.cursor = Some(cursor);
    }

    /// Requests keyboard focus for this widget.
    pub fn request_focus(&mut self, id: impl Into<String>) {
        let id = id.into();
        self.input.focus_id = Some(id.clone());
        self.focus_request = Some(id);
    }

    /// Takes the pending focus request, if any.
    pub fn take_focus_request(&mut self) -> Option<String> {
        self.focus_request.take()
    }

    /// Takes text that should be written to the platform clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard_write.take()
    }

    /// Requests that `text` be written to the platform clipboard.
    pub fn copy_to_clipboard(&mut self, text: impl Into<String>) {
        self.clipboard_write = Some(text.into());
    }

    /// Returns the persistent text editing state for `id`.
    #[must_use]
    pub fn text_state(&self, id: &str) -> TextState {
        self.input.text_states.get(id).cloned().unwrap_or_default()
    }

    /// Stores the persistent text editing state for `id`.
    pub fn set_text_state(&mut self, id: impl Into<String>, state: TextState) {
        self.input.text_states.insert(id.into(), state);
    }

    /// Turns Enter/Space into a click for a focused widget.
    pub fn keyboard_activate(&mut self, mut response: Response) -> Response {
        if response.focused && (self.input.key_space || self.input.key_enter) {
            response.pressed = true;
            response.released = true;
            response.clicked = true;
            self.actions.push(UiAction {
                id: response.id.clone(),
            });
        }
        response
    }

    /// Returns whether a widget has keyboard focus.
    #[must_use]
    pub fn focused(&self, id: &str) -> bool {
        self.input.focus_id.as_deref() == Some(id)
    }

    /// Creates a constrained child builder at the parent's current layout point.
    #[must_use]
    pub fn child(&self) -> Self {
        let max_rect = self.layout.available_rect_before_wrap();
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, *self.layout.layout(), self.layout.spacing()),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
            container: ContainerKind::None,
            input: self.input.clone(),
            actions: Vec::new(),
            overlays: Vec::new(),
            paint_nodes: Vec::new(),
            cursor: None,
            focus_request: None,
            focusables: Vec::new(),
            widget_infos: Vec::new(),
            clipboard_write: None,
            min_size: None,
            surface: None,
        }
    }

    /// Merges a child builder into this builder and advances the parent cursor.
    pub fn add(&mut self, mut child: Self) {
        self.merge_child_metadata(&mut child);
        let (node, size) = child.finish_with_size();
        self.add_node(node, size);
    }

    /// Merges a child builder and returns the interaction response for its rect.
    pub fn add_with_response(&mut self, mut child: Self, id: impl Into<String>) -> Response {
        self.merge_child_metadata(&mut child);
        let (node, size) = child.finish_with_size();
        let rect = self.add_node(node, size);
        self.response(id.into(), rect)
    }

    /// Adds a prebuilt vertical scroll viewport and merges the content's frame
    /// metadata (actions, focus, text state, cursor, metrics) back into this builder.
    pub(crate) fn add_vertical_scroll_area(
        &mut self,
        mut content: Self,
        id: impl Into<String>,
        offset: Vec2,
        viewport: Option<Vec2>,
    ) -> Response {
        self.merge_child_metadata(&mut content);
        let node = UiNode::scroll_with(Axis::Vertical, offset, viewport, content.finish());
        let rect = self.push(node);
        self.passive_response(id.into(), rect)
    }

    fn merge_child_metadata(&mut self, child: &mut Self) {
        self.actions.append(&mut child.actions);
        self.overlays.append(&mut child.overlays);
        self.focusables.append(&mut child.focusables);
        self.widget_infos.append(&mut child.widget_infos);
        self.input.text_states = std::mem::take(&mut child.input.text_states);
        self.input
            .scroll_metrics
            .extend(std::mem::take(&mut child.input.scroll_metrics));
        if child.clipboard_write.is_some() {
            self.clipboard_write = child.clipboard_write.take();
        }
        if child.cursor.is_some() {
            self.cursor = child.cursor;
        }
        if let Some(focus) = child.focus_request.take() {
            self.focus_request = Some(focus);
        }
    }

    /// Creates a child builder with an explicit maximum size.
    #[must_use]
    pub fn child_sized(&self, size: Vec2) -> Self {
        let mut child = self.child();
        child.layout.set_max_size(size);
        child
    }

    /// Creates a builder rooted at an explicit screen rectangle.
    #[must_use]
    pub fn child_at(&self, rect: Rect) -> Self {
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(rect, *self.layout.layout(), self.layout.spacing()),
            clip_rect: rect,
            id: self.id.wrapping_add(1),
            container: ContainerKind::None,
            input: self.input.clone(),
            actions: Vec::new(),
            overlays: Vec::new(),
            paint_nodes: Vec::new(),
            cursor: None,
            focus_request: None,
            focusables: Vec::new(),
            widget_infos: Vec::new(),
            clipboard_write: None,
            min_size: None,
            surface: None,
        }
    }

    /// Adds an overlay child painted above the normal flow at `rect`.
    pub fn overlay(&mut self, mut child: Self, rect: Rect) {
        self.actions.append(&mut child.actions);
        self.focusables.append(&mut child.focusables);
        self.widget_infos.append(&mut child.widget_infos);
        self.input.text_states = std::mem::take(&mut child.input.text_states);
        self.input
            .scroll_metrics
            .extend(std::mem::take(&mut child.input.scroll_metrics));
        if child.clipboard_write.is_some() {
            self.clipboard_write = child.clipboard_write.take();
        }
        if child.cursor.is_some() {
            self.cursor = child.cursor;
        }
        if let Some(focus) = child.focus_request.take() {
            self.focus_request = Some(focus);
        }
        self.overlays.push(UiNode::overlay(rect, child.finish()));
    }

    /// Adds an overlay child and returns its interaction response.
    pub fn overlay_with_response(
        &mut self,
        mut child: Self,
        rect: Rect,
        id: impl Into<String>,
    ) -> Response {
        self.actions.append(&mut child.actions);
        self.overlays.append(&mut child.overlays);
        self.focusables.append(&mut child.focusables);
        self.widget_infos.append(&mut child.widget_infos);
        self.input.text_states = std::mem::take(&mut child.input.text_states);
        self.input
            .scroll_metrics
            .extend(std::mem::take(&mut child.input.scroll_metrics));
        if child.clipboard_write.is_some() {
            self.clipboard_write = child.clipboard_write.take();
        }
        if child.cursor.is_some() {
            self.cursor = child.cursor;
        }
        if let Some(focus) = child.focus_request.take() {
            self.focus_request = Some(focus);
        }
        self.overlays.push(UiNode::overlay(rect, child.finish()));
        self.response(id.into(), rect)
    }

    /// Creates a column child builder at the current layout point.
    #[must_use]
    pub fn column(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::new(Vec2::new(0.0, gap)),
            ContainerKind::Column { gap, padding },
        )
    }

    /// Creates a row child builder at the current layout point.
    #[must_use]
    pub fn row(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::TOP),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: false,
            },
        )
    }

    /// Creates a visually centered row for non-interactive child content.
    ///
    /// Child hit rects are not corrected by the scene pass, so interactive
    /// children must use [`Self::row`] or [`Self::row_centered`] instead.
    #[must_use]
    pub(crate) fn row_centered_visual(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::Center),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: true,
            },
        )
    }

    /// Creates a row child builder.
    ///
    /// Vertical centering is intentionally not applied during the build pass:
    /// responses are produced before the final row height is known, so centering
    /// there would make hit rects disagree with the painted scene. Call sites
    /// that need fixed-height centering should use an explicit sized container.
    #[must_use]
    pub fn row_centered(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::TOP),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: false,
            },
        )
    }

    /// Creates a grid child builder at the current layout point.
    #[must_use]
    pub fn grid(&self, columns: usize, spacing: Vec2) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::default(),
            ContainerKind::Grid { columns, spacing },
        )
    }

    /// Creates a stack child builder at the current layout point.
    #[must_use]
    pub fn stack(&self, padding: Padding) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::default(),
            ContainerKind::Stack { padding },
        )
    }

    fn container_builder(
        &self,
        layout: Layout,
        spacing: Spacing,
        container: ContainerKind,
    ) -> Self {
        let outer = self.layout.available_rect_before_wrap();
        let padding = container.padding();
        let max_rect = Rect::from_min_size(
            outer.min + egui::vec2(padding.left, padding.top),
            (outer.size() - padding.size()).max(Vec2::ZERO),
        );
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, layout, spacing),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
            container,
            input: self.input.clone(),
            actions: Vec::new(),
            overlays: Vec::new(),
            paint_nodes: Vec::new(),
            cursor: None,
            focus_request: None,
            focusables: Vec::new(),
            widget_infos: Vec::new(),
            clipboard_write: None,
            min_size: None,
            surface: None,
        }
    }

    /// Returns the maximum rectangle available to this builder.
    #[must_use]
    pub fn max_rect(&self) -> Rect {
        self.layout.max_rect()
    }

    /// Applies a surface style to this builder.
    ///
    /// The surface paints behind the builder's content and covers its final
    /// size, including padding.
    pub fn set_surface(&mut self, style: SurfaceStyle) {
        self.surface = Some(style);
    }

    /// Creates a styled column child with the surface's gap and padding.
    #[must_use]
    pub fn styled_column(&self, style: SurfaceStyle) -> Self {
        let mut child = self.column(style.gap, style.padding);
        child.surface = Some(style);
        if let Some(size) = style.min_size {
            child.set_min_size(size);
        }
        child
    }

    /// Creates a styled row child with the surface's gap and padding.
    #[must_use]
    pub fn styled_row(&self, style: SurfaceStyle) -> Self {
        let mut child = self.row(style.gap, style.padding);
        child.surface = Some(style);
        if let Some(size) = style.min_size {
            child.set_min_size(size);
        }
        child
    }

    /// Creates a styled stack child with the surface's padding.
    #[must_use]
    pub fn styled_stack(&self, style: SurfaceStyle) -> Self {
        let mut child = self.stack(style.padding);
        child.surface = Some(style);
        if let Some(size) = style.min_size {
            child.set_min_size(size);
        }
        child
    }

    /// Returns the current layout rectangle for this builder.
    #[must_use]
    pub fn min_rect(&self) -> Rect {
        self.layout.min_rect()
    }

    /// Returns the output size, including container padding.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.min_rect().size() + self.container.padding().size()
    }

    /// Adds a raw widget node and returns its placed rectangle.
    pub fn add_widget(&mut self, node: UiNode) -> Rect {
        self.push(node)
    }

    /// Adds a raw widget node and returns its interaction response.
    pub fn add_widget_with_response(&mut self, node: UiNode, id: impl Into<String>) -> Response {
        let rect = self.push(node);
        self.response(id.into(), rect)
    }

    pub(crate) fn set_last_text_edit_hovered(&mut self, hovered: bool) {
        if let Some(node) = self.nodes.last_mut()
            && let crate::ui_layout::UiKind::TextEdit {
                hovered: node_hovered,
                ..
            } = &mut node.kind
        {
            *node_hovered = hovered;
        }
    }

    pub(crate) fn translate_layout(&mut self, delta: Vec2) {
        self.layout.translate(delta);
        self.clip_rect = self.clip_rect.translate(delta);
    }

    pub(crate) fn next_widget_position(&self) -> Pos2 {
        self.layout.next_widget_position()
    }

    pub(crate) fn layout_origin(&self) -> Pos2 {
        self.layout.available_rect_before_wrap().min
    }

    /// Returns the remaining space before wrapping.
    #[must_use]
    pub fn available_size(&self) -> Vec2 {
        self.layout.available_size_before_wrap()
    }

    /// Measures text with the same engine used by builder layout.
    #[must_use]
    pub fn measure_text(&self, text: &str, style: &UiTextStyle, wrap_width: f32) -> Vec2 {
        with_engine(|engine| engine.measure(text, &style.font, wrap_width))
    }

    /// Adds a label with the default text style.
    pub fn label(&mut self, text: impl Into<String>) {
        self.label_with_style(text, UiTextStyle::default());
    }

    /// Adds a label with an explicit text style.
    pub fn label_with_style(&mut self, text: impl Into<String>, style: UiTextStyle) {
        self.push(UiNode::label_with_style(text, style));
    }

    /// Adds a left-aligned label vertically centered in a fixed-size box.
    pub fn label_left_centered(&mut self, text: impl Into<String>, style: UiTextStyle, size: Vec2) {
        self.push(
            UiNode::label_aligned(text, style, crate::ui_layout::LabelAlign::LeftCenter)
                .with_size(SizePolicy::fixed(size)),
        );
    }

    /// Adds a label centered inside a fixed-size box.
    pub fn label_centered(&mut self, text: impl Into<String>, style: UiTextStyle, size: Vec2) {
        self.push(
            UiNode::label_aligned(text, style, crate::ui_layout::LabelAlign::Center)
                .with_size(SizePolicy::fixed(size)),
        );
    }

    /// Adds a button with the default text style.
    ///
    /// The text doubles as the stable widget id. Use [`Self::button_with_id`]
    /// when labels may repeat.
    pub fn button(&mut self, text: impl Into<String>) -> Response {
        let text = text.into();
        self.button_with_style(text.clone(), text, UiTextStyle::default(), true)
    }

    /// Adds a button with an explicit stable id.
    pub fn button_with_id(&mut self, id: impl Into<String>, text: impl Into<String>) -> Response {
        self.button_with_style(
            id,
            text,
            UiTextStyle {
                font: UiFont::proportional(12.0),
                color: Theme::default().text,
            },
            true,
        )
    }

    /// Adds a button with an explicit text style.
    pub fn button_with_style(
        &mut self,
        id: impl Into<String>,
        text: impl Into<String>,
        style: UiTextStyle,
        enabled: bool,
    ) -> Response {
        let id = id.into();
        let text = text.into();
        let rect = self.push(UiNode::button_with_style(
            id.clone(),
            text.clone(),
            style,
            enabled,
        ));
        self.record_widget_info(WidgetInfo {
            id: id.clone(),
            widget_type: WidgetType::Button,
            label: Some(text),
            enabled,
            selected: None,
        });
        let response = self.response(id, rect);
        let response = self.keyboard_activate(response);
        if let Some(node) = self.nodes.last_mut()
            && let UiKind::Button {
                hovered, active, ..
            } = &mut node.kind
        {
            *hovered = response.hovered;
            *active = response.pressed || (response.dragged && response.hovered);
        }
        response
    }

    /// Adds a selectable button with an egui-like selected state.
    pub fn button_selectable_with_id(
        &mut self,
        id: impl Into<String>,
        text: impl Into<String>,
        selected: bool,
    ) -> Response {
        let id = id.into();
        let text = text.into();
        let style = UiTextStyle {
            font: UiFont::proportional(12.0),
            color: Theme::default().text,
        };
        self.record_widget_info(WidgetInfo {
            id: id.clone(),
            widget_type: WidgetType::Button,
            label: Some(text.clone()),
            enabled: true,
            selected: Some(selected),
        });
        let rect = self.push(UiNode::button_with_style(id.clone(), text, style, true));
        if let Some(node) = self.nodes.last_mut()
            && let UiKind::Button {
                selected: node_selected,
                ..
            } = &mut node.kind
        {
            *node_selected = selected;
        }
        let response = self.response(id, rect);
        self.keyboard_activate(response)
    }

    /// Allocates a widget area and returns its interaction response.
    pub fn interact(&mut self, id: impl Into<String>, size: Vec2) -> Response {
        let id = id.into();
        let rect = self.push(UiNode::spacer(size));
        self.response(id, rect)
    }

    /// Adds a separator spanning the current available width.
    pub fn separator(&mut self) {
        self.push(UiNode::separator());
    }

    /// Adds fixed empty space.
    pub fn spacer(&mut self, size: Vec2) {
        self.push(UiNode::spacer(size));
    }

    /// Limits the layout width/height available to this builder.
    pub fn set_max_size(&mut self, size: Vec2) {
        self.layout.set_max_size(size);
    }

    /// Expands the builder's returned size without moving the layout cursor.
    pub fn set_min_size(&mut self, size: Vec2) {
        self.min_size = Some(self.min_size.map_or(size, |current| current.max(size)));
    }

    /// Adds a guest-egui leaf with a stable key and fixed size.
    pub fn guest_egui(&mut self, key: impl Into<String>, size: Vec2) {
        self.push(UiNode::guest_egui(key, size));
    }

    /// Adds a drawing primitive with a fixed size and returns its rect.
    pub fn shape(&mut self, shape: UiShape, size: Vec2) -> Rect {
        self.push(UiNode::shape(shape, size))
    }

    /// Paints a drawing primitive at the current cursor without advancing layout.
    ///
    /// Use this for backgrounds, borders, grid lines, and other decoration that
    /// must not consume layout space.
    pub fn paint_shape(&mut self, shape: UiShape, size: Vec2) {
        let pos = self.layout.next_widget_position();
        let rect = Rect::from_min_size(pos, size);
        self.paint_nodes
            .push(UiNode::overlay(rect, UiNode::shape(shape, size)));
    }

    /// Paints a shape at an explicit absolute origin.
    pub fn paint_shape_at(&mut self, origin: Pos2, shape: UiShape, size: Vec2) {
        self.paint_nodes.push(UiNode::overlay(
            Rect::from_min_size(origin, size),
            UiNode::shape(shape, size),
        ));
    }

    /// Paints a filled and/or stroked rounded rectangle at an explicit origin.
    pub fn paint_rect_at(
        &mut self,
        origin: Pos2,
        rect: Rect,
        fill: Option<UiColor>,
        stroke: Option<(UiColor, f32)>,
        corner: f32,
    ) {
        let size = rect.size();
        self.paint_shape_at(
            origin,
            UiShape::Rect {
                rect,
                fill,
                stroke,
                corner,
            },
            size,
        );
    }

    /// Paints a host texture without advancing layout.
    pub fn paint_image(&mut self, rect: Rect, key: impl Into<String>, tint: UiColor) {
        self.paint_shape(
            UiShape::Image {
                rect,
                key: key.into(),
                tint,
            },
            rect.size(),
        );
    }

    /// Paints a filled rounded rectangle without advancing layout.
    pub fn paint_rect_filled(&mut self, rect: Rect, color: UiColor, corner: f32) {
        let size = rect.size();
        self.paint_shape(
            UiShape::Rect {
                rect,
                fill: Some(color),
                stroke: None,
                corner,
            },
            size,
        );
    }

    /// Paints a filled and/or stroked rounded rectangle without advancing layout.
    pub fn paint_rect(
        &mut self,
        rect: Rect,
        fill: Option<UiColor>,
        stroke: Option<(UiColor, f32)>,
        corner: f32,
    ) {
        let size = rect.size();
        self.paint_shape(
            UiShape::Rect {
                rect,
                fill,
                stroke,
                corner,
            },
            size,
        );
    }

    /// Paints a stroked rounded rectangle without advancing layout.
    pub fn paint_rect_stroke(&mut self, rect: Rect, color: UiColor, width: f32, corner: f32) {
        let size = rect.size();
        self.paint_shape(
            UiShape::Rect {
                rect,
                fill: None,
                stroke: Some((color, width)),
                corner,
            },
            size,
        );
    }

    /// Paints a polyline without advancing layout.
    pub fn paint_line(&mut self, points: Vec<Pos2>, color: UiColor, width: f32, size: Vec2) {
        self.paint_shape(
            UiShape::Line {
                points,
                color,
                width,
            },
            size,
        );
    }

    /// Paints a circle without advancing layout.
    pub fn paint_polygon(&mut self, points: Vec<Pos2>, fill: UiColor, size: Vec2) {
        self.paint_shape_at(
            Pos2::ZERO,
            UiShape::Polygon {
                points,
                fill: Some(fill),
                stroke: None,
            },
            size,
        );
    }

    pub fn paint_circle(
        &mut self,
        center: Pos2,
        radius: f32,
        fill: Option<UiColor>,
        stroke: Option<(UiColor, f32)>,
        size: Vec2,
    ) {
        self.paint_shape(
            UiShape::Circle {
                center,
                radius,
                fill,
                stroke,
            },
            size,
        );
    }

    /// Adds a filled rounded rectangle in node-local coordinates.
    pub fn rect_filled(&mut self, rect: Rect, color: UiColor, corner: f32) -> Rect {
        let size = rect.size();
        self.shape(
            UiShape::Rect {
                rect,
                fill: Some(color),
                stroke: None,
                corner,
            },
            size,
        )
    }

    /// Adds a stroked rounded rectangle in node-local coordinates.
    pub fn rect_stroke(&mut self, rect: Rect, color: UiColor, width: f32, corner: f32) -> Rect {
        let size = rect.size();
        self.shape(
            UiShape::Rect {
                rect,
                fill: None,
                stroke: Some((color, width)),
                corner,
            },
            size,
        )
    }

    /// Adds a polyline in node-local coordinates.
    pub fn line(&mut self, points: Vec<Pos2>, color: UiColor, width: f32, size: Vec2) -> Rect {
        self.shape(
            UiShape::Line {
                points,
                color,
                width,
            },
            size,
        )
    }

    /// Adds a host texture in node-local coordinates.
    pub fn image(&mut self, rect: Rect, key: impl Into<String>, tint: UiColor) -> Rect {
        let size = rect.size();
        self.shape(
            UiShape::Image {
                rect,
                key: key.into(),
                tint,
            },
            size,
        )
    }

    /// Adds a circle in node-local coordinates.
    pub fn circle(
        &mut self,
        center: Pos2,
        radius: f32,
        fill: Option<UiColor>,
        stroke: Option<(UiColor, f32)>,
        size: Vec2,
    ) -> Rect {
        self.shape(
            UiShape::Circle {
                center,
                radius,
                fill,
                stroke,
            },
            size,
        )
    }

    /// Finishes the builder as a renderer node.
    #[must_use]
    pub fn finish(self) -> UiNode {
        self.finish_with_size().0
    }

    /// Lays out this builder into a placed scene.
    #[must_use]
    pub fn scene(self, available: Vec2) -> Scene {
        let (node, _) = self.finish_with_size();
        with_engine(|engine| Scene::layout(&node, available, engine))
    }

    fn finish_with_size(self) -> (UiNode, Vec2) {
        let content_size = self.min_rect().size();
        let size = (content_size + self.container.padding().size())
            .max(self.min_size.unwrap_or(Vec2::ZERO));
        let gap = self.layout.spacing().item_spacing.y;
        let mut paint_nodes = self.paint_nodes;
        if let Some(surface) = self.surface
            && (surface.fill.is_some() || surface.stroke.is_some())
        {
            paint_nodes.insert(
                0,
                UiNode::shape(
                    UiShape::Rect {
                        rect: Rect::from_min_size(Pos2::ZERO, size),
                        fill: surface.fill,
                        stroke: surface.stroke,
                        corner: surface.corner_radius,
                    },
                    size,
                ),
            );
        }
        let mut nodes = self.nodes;
        let flow = match self.container {
            ContainerKind::None => match nodes.len() {
                0 => UiNode::spacer(Vec2::ZERO),
                1 => nodes.remove(0),
                _ => UiNode::column(nodes).with_gap(gap),
            },
            ContainerKind::Column { gap, padding } => {
                UiNode::column(nodes).with_gap(gap).with_padding(padding)
            }
            ContainerKind::Row {
                gap,
                padding,
                centered,
            } => UiNode::row(nodes)
                .with_gap(gap)
                .with_padding(padding)
                .with_centered(centered),
            ContainerKind::Stack { padding } => UiNode::stack(nodes).with_padding(padding),
            ContainerKind::Grid { columns, spacing } => UiNode::grid(columns, spacing, nodes),
        };
        let node = if self.overlays.is_empty() && paint_nodes.is_empty() {
            flow
        } else {
            let mut children = Vec::with_capacity(paint_nodes.len() + self.overlays.len() + 1);
            // Decorative paint nodes sit behind the flow layout and never consume space.
            children.extend(paint_nodes);
            children.push(flow);
            children.extend(self.overlays);
            UiNode::stack(children)
        };
        (node.with_size(SizePolicy::fixed(size)), size)
    }

    fn push(&mut self, node: UiNode) -> Rect {
        let available = self.layout.available_size_before_wrap();
        let size = with_engine(|engine| node.measure_with(engine, available));
        self.add_node(node, size)
    }

    fn add_node(&mut self, node: UiNode, size: Vec2) -> Rect {
        let rect = Rect::from_min_size(self.layout.next_widget_position(), size);
        self.layout.advance_cursor_after_rect(rect);
        self.nodes.push(node.with_size(SizePolicy::fixed(size)));
        rect
    }

    fn passive_response(&mut self, id: String, rect: Rect) -> Response {
        let hovered = self
            .input
            .pointer_pos
            .is_some_and(|pointer| rect.contains(pointer));
        let pressed = hovered && self.input.pointer_pressed;
        let released = hovered && self.input.pointer_released;
        let active = self.input.active_id.as_deref() == Some(id.as_str());
        let dragged = active && self.input.pointer_down;
        let drag_delta = if dragged {
            self.input.pointer_delta
        } else {
            Vec2::ZERO
        };
        Response {
            id,
            rect,
            hovered,
            pressed,
            released,
            clicked: released && active,
            drag_started: pressed,
            dragged,
            drag_stopped: active && self.input.pointer_released,
            focused: false,
            drag_delta,
        }
    }

    fn response(&mut self, id: String, rect: Rect) -> Response {
        let hovered = self
            .input
            .pointer_pos
            .is_some_and(|pointer| rect.contains(pointer));
        let pressed = hovered && self.input.pointer_pressed;
        let released = hovered && self.input.pointer_released;
        let active = self.input.active_id.as_deref() == Some(id.as_str());
        let dragged = active && self.input.pointer_down;
        let drag_started = pressed;
        let drag_stopped = active && self.input.pointer_released;
        let focused = self.input.focus_id.as_deref() == Some(id.as_str());
        let drag_delta = if dragged {
            self.input.pointer_delta
        } else {
            Vec2::ZERO
        };
        self.focusables.push(id.clone());
        if pressed {
            self.actions.push(UiAction { id: id.clone() });
            self.focus_request = Some(id.clone());
        }
        Response {
            id,
            rect,
            hovered,
            pressed,
            released,
            clicked: released && active,
            drag_started,
            dragged,
            drag_stopped,
            focused,
            drag_delta,
        }
    }
}

impl UiBuilder {
    /// Returns the placed root for tests and host adapters.
    #[must_use]
    pub fn placed(self, available: Vec2) -> PlacedNode {
        self.scene(available).root
    }
}
