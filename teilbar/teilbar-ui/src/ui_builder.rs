//! Guest-owned immediate-mode UI builder.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use egui::emath::{Align, Pos2, Rect, Vec2};
use egui::{Align2, Color32, FontFamily, FontId};
use serde::{Deserialize, Serialize};

use crate::style::SurfaceStyle;
use crate::ui_layout::{
    Axis, Direction, Layout, LayoutUi, Padding, PlacedNode, Scene, SizePolicy, Spacing,
    TextMeasurer, UiColor, UiFont, UiFontFamily, UiKind, UiNode, UiShape, UiTextStyle,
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

#[derive(Clone, Copy, Default)]
struct ButtonState {
    enabled: bool,
    hovered: bool,
    active: bool,
    selected: bool,
    focused: bool,
    clicked: bool,
}

fn button_appearance(
    style: &egui::Style,
    state: ButtonState,
) -> crate::ui_layout::ButtonAppearance {
    let mut visuals = interaction_visuals(
        style,
        InteractionState {
            enabled: state.enabled,
            hovered: state.hovered,
            active: state.active,
            focused: state.focused,
            clicked: state.clicked,
        },
    );
    if state.selected {
        visuals.weak_bg_fill = style.visuals.selection.bg_fill;
        visuals.bg_fill = style.visuals.selection.bg_fill;
        visuals.fg_stroke = style.visuals.selection.stroke;
    }
    crate::ui_layout::ButtonAppearance {
        padding: style.spacing.button_padding,
        min_size: Vec2::new(0.0, style.spacing.interact_size.y),
        fill: ui_color_from_egui(visuals.weak_bg_fill),
        stroke: (visuals.bg_stroke.width > 0.0).then(|| {
            (
                ui_color_from_egui(visuals.bg_stroke.color),
                visuals.bg_stroke.width,
            )
        }),
        corner: f32::from(visuals.corner_radius.nw),
        expansion: visuals.expansion,
        text_color: ui_color_from_egui(visuals.text_color()),
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct InteractionState {
    pub enabled: bool,
    pub hovered: bool,
    pub active: bool,
    pub focused: bool,
    pub clicked: bool,
}

pub(crate) fn interaction_visuals(
    style: &egui::Style,
    state: InteractionState,
) -> egui::style::WidgetVisuals {
    let widgets = &style.visuals.widgets;
    if !state.enabled {
        widgets.noninteractive
    } else if state.active || state.focused || state.clicked {
        widgets.active
    } else if state.hovered {
        widgets.hovered
    } else {
        widgets.inactive
    }
}

/// Inherited widget and text style for one builder subtree.
///
/// A child builder clones its parent's style, so a change applies only to the
/// builder it is set on and to builders created after it. `egui_style` is the
/// source of truth for widget visuals, spacing, and text sizes; setting it
/// gives `UiBuilder` the same theming surface as `egui::Ui`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiStyle {
    /// Application-owned surface palette. Widget drawing uses `egui_style`.
    pub theme: Theme,
    /// Full egui style: visuals, spacing, text styles, interaction, animation.
    pub egui_style: egui::Style,
    /// Default label and body text.
    pub body: UiTextStyle,
    /// Section heading text.
    pub heading: UiTextStyle,
    /// Small and secondary text.
    pub small: UiTextStyle,
    /// Monospace code text.
    pub monospace: UiTextStyle,
    /// Default button text.
    pub button: UiTextStyle,
    /// Indentation used by [`UiBuilder::indent`].
    pub indent: f32,
    /// Default control size for allocation helpers.
    pub interact_size: Vec2,
    /// Text wrapping policy.
    pub wrap_mode: TextWrapMode,
    /// Whether labels wrap at the available width.
    pub wrap_text: bool,
    /// Vertical alignment for text within allocated space.
    pub text_valign: Align,
    /// Whether widgets accept input.
    pub enabled: bool,
    /// Whether this builder is painted.
    pub visible: bool,
    /// Multiplicative opacity in `0..=1`.
    pub opacity: f32,
}

impl Default for UiStyle {
    fn default() -> Self {
        Self::from_egui_style(egui::Style::default())
    }
}

impl UiStyle {
    /// Builds a style from egui's full style. This is the parity path.
    #[must_use]
    pub fn from_egui_style(style: egui::Style) -> Self {
        let body = text_style_from_egui(&style, egui::TextStyle::Body);
        let heading = text_style_from_egui(&style, egui::TextStyle::Heading);
        let small = text_style_from_egui(&style, egui::TextStyle::Small);
        let monospace = text_style_from_egui(&style, egui::TextStyle::Monospace);
        let button = text_style_from_egui(&style, egui::TextStyle::Button);
        let wrap_mode = wrap_mode_from_egui(style.wrap_mode.unwrap_or(egui::TextWrapMode::Wrap));
        let wrap_text = wrap_mode != TextWrapMode::Extend;
        Self {
            theme: Theme::default(),
            egui_style: style,
            body,
            heading,
            small,
            monospace,
            button,
            indent: 18.0,
            interact_size: egui::vec2(40.0, 18.0),
            wrap_mode,
            wrap_text,
            text_valign: Align::Center,
            enabled: true,
            visible: true,
            opacity: 1.0,
        }
    }

    /// Builds a legacy style from the application-owned `Theme` palette.
    #[must_use]
    pub fn from_theme(theme: Theme) -> Self {
        Self {
            theme,
            egui_style: egui::Style::default(),
            body: UiTextStyle {
                font: UiFont::proportional(12.5),
                color: theme.text,
            },
            heading: UiTextStyle {
                font: UiFont::proportional(16.0),
                color: theme.text,
            },
            small: UiTextStyle {
                font: UiFont::proportional(10.5),
                color: theme.text_muted,
            },
            monospace: UiTextStyle {
                font: UiFont::monospace(12.0),
                color: theme.text,
            },
            button: UiTextStyle {
                font: UiFont::proportional(12.5),
                color: theme.text,
            },
            indent: 18.0,
            interact_size: egui::vec2(40.0, 18.0),
            wrap_mode: TextWrapMode::Wrap,
            wrap_text: true,
            text_valign: Align::Center,
            enabled: true,
            visible: true,
            opacity: 1.0,
        }
    }

    /// Returns the full egui style.
    #[must_use]
    pub fn egui_style(&self) -> &egui::Style {
        &self.egui_style
    }

    /// Returns the full egui style mutably.
    pub fn egui_style_mut(&mut self) -> &mut egui::Style {
        &mut self.egui_style
    }

    /// Replaces the full egui style and refreshes the derived text styles.
    pub fn set_egui_style(&mut self, style: egui::Style) {
        let body = text_style_from_egui(&style, egui::TextStyle::Body);
        let heading = text_style_from_egui(&style, egui::TextStyle::Heading);
        let small = text_style_from_egui(&style, egui::TextStyle::Small);
        let monospace = text_style_from_egui(&style, egui::TextStyle::Monospace);
        let button = text_style_from_egui(&style, egui::TextStyle::Button);
        self.wrap_mode = wrap_mode_from_egui(style.wrap_mode.unwrap_or(egui::TextWrapMode::Wrap));
        self.wrap_text = self.wrap_mode != TextWrapMode::Extend;
        self.egui_style = style;
        self.body = body;
        self.heading = heading;
        self.small = small;
        self.monospace = monospace;
        self.button = button;
    }
}

fn wrap_mode_from_egui(mode: egui::TextWrapMode) -> TextWrapMode {
    match mode {
        egui::TextWrapMode::Extend => TextWrapMode::Extend,
        egui::TextWrapMode::Wrap => TextWrapMode::Wrap,
        egui::TextWrapMode::Truncate => TextWrapMode::Truncate,
    }
}

pub(crate) fn ui_font_from_egui(font_id: &egui::FontId) -> UiFont {
    let family = match &font_id.family {
        egui::FontFamily::Proportional => UiFontFamily::Proportional,
        egui::FontFamily::Monospace => UiFontFamily::Monospace,
        egui::FontFamily::Name(name) => UiFontFamily::Name(name.to_string()),
    };
    UiFont {
        family,
        size: font_id.size,
    }
}

pub(crate) fn ui_color_from_egui(color: egui::Color32) -> UiColor {
    UiColor::rgba(color.r(), color.g(), color.b(), color.a())
}

fn text_style_from_egui(style: &egui::Style, text_style: egui::TextStyle) -> UiTextStyle {
    let font_id = style
        .text_styles
        .get(&text_style)
        .cloned()
        .unwrap_or_else(|| text_style.resolve(style));
    UiTextStyle {
        font: ui_font_from_egui(&font_id),
        color: ui_color_from_egui(style.visuals.text_color()),
    }
}

/// Persistent cursor and selection state for one text input.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextState {
    /// Cursor byte offset.
    pub cursor: usize,
    /// Selection anchor byte offset, if a selection is active.
    pub anchor: Option<usize>,
}

/// Pointer button identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerButton {
    /// Primary button.
    #[default]
    Primary,
    /// Secondary button.
    Secondary,
    /// Middle button.
    Middle,
    /// Extra button one.
    Extra1,
    /// Extra button two.
    Extra2,
}

/// Text wrapping policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextWrapMode {
    /// Do not wrap; let text extend horizontally.
    #[default]
    Extend,
    /// Wrap at the available width.
    Wrap,
    /// Truncate at the available width.
    Truncate,
}

/// Interaction sense for an allocated widget rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sense {
    /// Respond to clicks.
    pub click: bool,
    /// Respond to drags.
    pub drag: bool,
    /// Accept keyboard focus.
    pub focusable: bool,
}

impl Sense {
    /// Hover-only sense.
    pub const HOVER: Self = Self {
        click: false,
        drag: false,
        focusable: false,
    };
    /// Click sense.
    pub const CLICK: Self = Self {
        click: true,
        drag: false,
        focusable: true,
    };
    /// Drag sense.
    pub const DRAG: Self = Self {
        click: false,
        drag: true,
        focusable: true,
    };
    /// Click and drag sense.
    pub const CLICK_AND_DRAG: Self = Self {
        click: true,
        drag: true,
        focusable: true,
    };
    /// Keyboard-focusable but not pointer-interactive.
    pub const FOCUSABLE_NONINTERACTIVE: Self = Self {
        click: false,
        drag: false,
        focusable: true,
    };
}

/// One file involved in an OS drag-and-drop gesture.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiFileDrag {
    /// Path on the local filesystem, when available.
    pub path: Option<std::path::PathBuf>,
    /// Display name supplied by the platform.
    pub name: String,
    /// MIME type, when supplied by the platform.
    pub mime: String,
    /// File bytes for browser drops.
    pub bytes: Option<Arc<[u8]>>,
}

/// Persistent decoration state for one window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowState {
    /// Whether the window body is collapsed.
    pub collapsed: bool,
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
    /// Pointer buttons currently held.
    #[serde(default)]
    pub pointer_buttons_down: Vec<PointerButton>,
    /// Pointer button pressed this frame.
    #[serde(default)]
    pub pointer_button_pressed: Option<PointerButton>,
    /// Pointer button released this frame.
    #[serde(default)]
    pub pointer_button_released: Option<PointerButton>,
    /// Pointer button double-clicked this frame.
    #[serde(default)]
    pub pointer_button_double_clicked: Option<PointerButton>,
    /// Position where the current pointer press started.
    #[serde(default)]
    pub pointer_press_origin: Option<Pos2>,
    /// Pointer movement this frame, in points.
    pub pointer_delta: Vec2,
    /// Scroll wheel movement this frame.
    pub scroll_delta: Vec2,
    /// Multi-touch/zoom factor for this frame.
    #[serde(default)]
    pub zoom_delta: f32,
    /// Whether a text widget wants keyboard input this frame.
    #[serde(default)]
    pub wants_keyboard_input: bool,
    /// Native window maximized state, when known.
    #[serde(default)]
    pub viewport_maximized: Option<bool>,
    /// Keys pressed this frame, in event order.
    #[serde(default)]
    pub pressed_keys: Vec<egui::Key>,
    /// Files currently hovering over the window during an OS drag.
    #[serde(default)]
    pub hovered_files: Vec<UiFileDrag>,
    /// Files dropped on the window this frame.
    #[serde(default)]
    pub dropped_files: Vec<UiFileDrag>,
    /// Widget id currently captured by a drag, if any.
    pub active_id: Option<String>,
    /// Widget id currently holding keyboard focus, if any.
    pub focus_id: Option<String>,
    /// Widget id that held keyboard focus on the previous frame.
    #[serde(default)]
    pub previous_focus_id: Option<String>,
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
    /// Persistent window chrome state, keyed by window id.
    #[serde(default)]
    pub window_states: BTreeMap<String, WindowState>,
    /// Serialized payload currently being dragged, if any.
    #[serde(default)]
    pub drag_payload: Option<Vec<u8>>,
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

/// A platform window command requested by a widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiViewportCommand {
    /// Start a native window drag.
    StartDrag,
    /// Set the native window maximized state.
    SetMaximized(bool),
}

/// One action produced during a frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiAction {
    /// Stable widget id that produced the action.
    pub id: String,
    /// Serialized drag-and-drop payload, if the action starts a drag.
    #[serde(default)]
    pub payload: Option<Vec<u8>>,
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
    /// Whether the widget was double-clicked this frame.
    pub double_clicked: bool,
    /// Whether the widget was clicked with a non-primary button.
    pub secondary_clicked: bool,
    /// Whether the widget was middle-clicked this frame.
    pub middle_clicked: bool,
    /// Pointer button that produced the click.
    pub clicked_button: Option<PointerButton>,
    /// Whether the widget's value changed this frame.
    pub changed: bool,
    /// Whether the widget gained keyboard focus this frame.
    pub gained_focus: bool,
    /// Whether the widget lost keyboard focus this frame.
    pub lost_focus: bool,
    /// Pointer button held down on the widget.
    pub pointer_button_down_on: Option<PointerButton>,
    /// Pointer position when the interaction started.
    pub interact_pointer_pos: Option<Pos2>,
    /// Pointer position while hovering.
    pub hover_pos: Option<Pos2>,
    /// Whether the widget accepts input.
    pub enabled: bool,
    /// Interaction sense of the widget.
    pub sense: Sense,
}

impl Default for Response {
    fn default() -> Self {
        Self {
            id: String::new(),
            rect: Rect::ZERO,
            hovered: false,
            pressed: false,
            released: false,
            clicked: false,
            drag_started: false,
            dragged: false,
            drag_stopped: false,
            focused: false,
            drag_delta: Vec2::ZERO,
            double_clicked: false,
            secondary_clicked: false,
            middle_clicked: false,
            clicked_button: None,
            changed: false,
            gained_focus: false,
            lost_focus: false,
            pointer_button_down_on: None,
            interact_pointer_pos: None,
            hover_pos: None,
            enabled: true,
            sense: Sense::default(),
        }
    }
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

    /// Returns whether the widget was double-clicked this frame.
    #[must_use]
    pub fn double_clicked(&self) -> bool {
        self.double_clicked
    }

    /// Returns whether the widget was clicked with `button`.
    #[must_use]
    pub fn clicked_by(&self, button: PointerButton) -> bool {
        self.clicked && self.clicked_button == Some(button)
    }

    /// Returns whether the widget was clicked with a secondary button.
    #[must_use]
    pub fn secondary_clicked(&self) -> bool {
        self.clicked_by(PointerButton::Secondary)
    }

    /// Returns whether the widget was clicked with the middle button.
    #[must_use]
    pub fn middle_clicked(&self) -> bool {
        self.clicked_by(PointerButton::Middle)
    }

    /// Returns whether the widget was double-clicked with `button`.
    #[must_use]
    pub fn double_clicked_by(&self, button: PointerButton) -> bool {
        self.double_clicked && self.clicked_button == Some(button)
    }

    /// Returns whether a drag started with `button`.
    #[must_use]
    pub fn drag_started_by(&self, button: PointerButton) -> bool {
        self.drag_started && self.pointer_button_down_on == Some(button)
    }

    /// Returns whether a drag stopped with `button`.
    #[must_use]
    pub fn drag_stopped_by(&self, button: PointerButton) -> bool {
        self.drag_stopped && self.pointer_button_down_on == Some(button)
    }

    /// Returns whether the widget's value changed this frame.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// Returns whether the widget gained keyboard focus this frame.
    #[must_use]
    pub fn gained_focus(&self) -> bool {
        self.gained_focus
    }

    /// Returns whether the widget lost keyboard focus this frame.
    #[must_use]
    pub fn lost_focus(&self) -> bool {
        self.lost_focus
    }

    /// Returns whether the widget has keyboard focus.
    #[must_use]
    pub fn has_focus(&self) -> bool {
        self.focused
    }

    /// Returns the pointer button held down on the widget.
    #[must_use]
    pub fn pointer_button_down_on(&self) -> Option<PointerButton> {
        self.pointer_button_down_on
    }

    /// Returns the pointer position when the interaction started.
    #[must_use]
    pub fn interact_pointer_pos(&self) -> Option<Pos2> {
        self.interact_pointer_pos
    }

    /// Returns the pointer position while hovering.
    #[must_use]
    pub fn hover_pos(&self) -> Option<Pos2> {
        self.hover_pos
    }

    /// Returns whether the widget accepts input.
    #[must_use]
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the widget's interaction sense.
    #[must_use]
    pub fn sense(&self) -> Sense {
        self.sense
    }

    /// Returns whether the widget contains the pointer.
    #[must_use]
    pub fn contains_pointer(&self) -> bool {
        self.hovered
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
        let context = egui::Context::default();
        // Text measurement happens outside a normal host frame, so the font
        // atlas must exist before the first widget is added.
        let _ = context.run(egui::RawInput::default(), |_| {});
        Self {
            context,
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

    fn row_height(&self, font: &UiFont) -> f32 {
        let family = match &font.family {
            UiFontFamily::Monospace => FontFamily::Monospace,
            UiFontFamily::Name(name) if self.assets_version.is_some() => {
                FontFamily::Name(Arc::from(name.as_str()))
            }
            UiFontFamily::Proportional | UiFontFamily::Name(_) => FontFamily::Proportional,
        };
        let font_id = FontId::new(font.size, family);
        self.context.fonts(|fonts| fonts.row_height(&font_id))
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
        for family in &assets.families {
            let family_name = match family.name.as_str() {
                "Monospace" => FontFamily::Monospace,
                "Proportional" => FontFamily::Proportional,
                name => FontFamily::Name(Arc::from(name)),
            };
            // Keep epaint's default fonts as trailing fallbacks. Replacing the
            // family outright makes every symbol outside the supplied fonts
            // (arrows, bullets, ellipsis, ...) emit a missing-glyph warning on
            // every measured frame and render as an empty box.
            let entry = definitions.families.entry(family_name).or_default();
            let mut merged = family.fonts.clone();
            for font in entry.iter() {
                if !merged.contains(font) {
                    merged.push(font.clone());
                }
            }
            *entry = merged;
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

/// A widget that can be placed into a [`UiBuilder`].
pub trait Widget {
    /// Adds this widget to `ui` and returns its response.
    fn ui(self, ui: &mut UiBuilder) -> Response;
}

impl Widget for UiBuilder {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        let mut child = self;
        ui.merge_child_metadata(&mut child);
        let (node, size) = child.finish_with_size();
        let rect = ui.add_node(node, size);
        let id = ui.next_auto_id();
        ui.passive_response(id, rect)
    }
}

impl Widget for UiNode {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        let id = ui.next_auto_id();
        ui.add_widget_with_response(self, id)
    }
}

impl Widget for &str {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        let mut child = ui.stack(Padding::ZERO);
        child.label(self);
        let id = ui.next_auto_id();
        ui.add_with_response(child, id)
    }
}

impl Widget for String {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        self.as_str().ui(ui)
    }
}

impl Widget for &String {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        self.as_str().ui(ui)
    }
}

impl<F: FnOnce(&mut UiBuilder) -> Response> Widget for F {
    fn ui(self, ui: &mut UiBuilder) -> Response {
        self(ui)
    }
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
    viewport_commands: Vec<UiViewportCommand>,
    min_size: Option<Vec2>,
    fixed_size: Option<Vec2>,
    surface: Option<SurfaceStyle>,
    style: UiStyle,
    auto_id: u64,
    close_requested: bool,
    close_menu_requested: bool,
    sizing_pass: bool,
    scroll_to: Option<(Rect, Option<Align>)>,
    scroll_delta: Vec2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
enum ContainerKind {
    #[default]
    None,
    Column {
        gap: f32,
        padding: Padding,
        reverse: bool,
    },
    Row {
        gap: f32,
        padding: Padding,
        centered: bool,
        reverse: bool,
        wrap: bool,
    },
    Stack {
        padding: Padding,
    },
    Grid {
        columns: usize,
        spacing: Vec2,
    },
    Columns {
        columns: usize,
        gap: f32,
    },
}

impl ContainerKind {
    fn padding(self) -> Padding {
        match self {
            Self::None | Self::Grid { .. } | Self::Columns { .. } => Padding::ZERO,
            Self::Column { padding, .. } | Self::Row { padding, .. } | Self::Stack { padding } => {
                padding
            }
        }
    }
}

static DEFAULT_STYLE: OnceLock<UiStyle> = OnceLock::new();

/// Sets the style inherited by new root builders, once per process.
///
/// Hosts call this with their own egui style so guest-built trees match the
/// host's widget geometry. Child builders inherit the root style. Later calls
/// are ignored so parallel tests cannot change the style mid-frame.
pub fn set_default_style(style: UiStyle) {
    let _ = DEFAULT_STYLE.set(style);
}

/// Returns the style inherited by new root builders.
#[must_use]
pub fn default_style() -> UiStyle {
    DEFAULT_STYLE.get().cloned().unwrap_or_default()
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
            viewport_commands: Vec::new(),
            min_size: None,
            fixed_size: None,
            surface: None,
            style: default_style(),
            auto_id: 0,
            close_requested: false,
            close_menu_requested: false,
            sizing_pass: false,
            scroll_to: None,
            scroll_delta: Vec2::ZERO,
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

    /// Returns the inherited style for this builder.
    #[must_use]
    pub fn style(&self) -> &UiStyle {
        &self.style
    }

    /// Returns the inherited style mutably.
    pub fn style_mut(&mut self) -> &mut UiStyle {
        &mut self.style
    }

    /// Replaces the inherited style.
    pub fn set_style(&mut self, style: UiStyle) {
        self.style = style;
    }

    /// Returns the full egui style.
    #[must_use]
    pub fn egui_style(&self) -> &egui::Style {
        self.style.egui_style()
    }

    /// Returns the full egui style mutably.
    pub fn egui_style_mut(&mut self) -> &mut egui::Style {
        self.style.egui_style_mut()
    }

    /// Replaces the full egui style and refreshes derived text styles.
    pub fn set_egui_style(&mut self, style: egui::Style) {
        self.style.set_egui_style(style);
    }

    /// Returns the style theme.
    #[must_use]
    pub fn theme(&self) -> Theme {
        self.style.theme
    }

    /// Replaces the theme and rebuilds the default text styles.
    pub fn set_theme(&mut self, theme: Theme) {
        let mut style = UiStyle::from_theme(theme);
        style.enabled = self.style.enabled;
        style.visible = self.style.visible;
        style.opacity = self.style.opacity;
        style.wrap_text = self.style.wrap_text;
        self.style = style;
    }

    /// Returns whether widgets in this builder accept input.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.style.enabled
    }

    /// Enables or disables widgets in this builder subtree.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.style.enabled = enabled;
    }

    /// Disables widgets in this builder subtree.
    pub fn disable(&mut self) {
        self.style.enabled = false;
    }

    /// Returns whether this builder is painted.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.style.visible
    }

    /// Shows or hides this builder subtree.
    pub fn set_visible(&mut self, visible: bool) {
        self.style.visible = visible;
    }

    /// Hides this builder subtree.
    pub fn set_invisible(&mut self) {
        self.style.visible = false;
    }

    /// Returns the inherited opacity.
    #[must_use]
    pub fn opacity(&self) -> f32 {
        self.style.opacity
    }

    /// Replaces the inherited opacity, clamped to `0..=1`.
    pub fn set_opacity(&mut self, opacity: f32) {
        self.style.opacity = opacity.clamp(0.0, 1.0);
    }

    /// Multiplies the inherited opacity.
    pub fn multiply_opacity(&mut self, opacity: f32) {
        self.style.opacity = (self.style.opacity * opacity).clamp(0.0, 1.0);
    }

    /// Returns whether labels wrap at the available width.
    #[must_use]
    pub fn wrap_text(&self) -> bool {
        self.style.wrap_text
    }

    /// Enables or disables label wrapping.
    pub fn set_wrap_text(&mut self, wrap: bool) {
        self.style.wrap_text = wrap;
    }

    /// Returns the text wrapping policy.
    #[must_use]
    pub fn wrap_mode(&self) -> TextWrapMode {
        self.style.wrap_mode
    }

    /// Sets the text wrapping policy.
    pub fn set_wrap_mode(&mut self, mode: TextWrapMode) {
        self.style.wrap_mode = mode;
        self.style.wrap_text = matches!(mode, TextWrapMode::Wrap | TextWrapMode::Truncate);
    }

    /// Returns the vertical text alignment.
    #[must_use]
    pub fn text_valign(&self) -> Align {
        self.style.text_valign
    }

    /// Sets the vertical text alignment.
    pub fn set_text_valign(&mut self, align: Align) {
        self.style.text_valign = align;
    }

    /// Returns the egui visuals.
    #[must_use]
    pub fn visuals(&self) -> &egui::Visuals {
        &self.style.egui_style.visuals
    }

    /// Returns the egui visuals mutably.
    ///
    /// This does not rebuild the derived text styles; use
    /// [`Self::set_egui_style`] for that.
    pub fn visuals_mut(&mut self) -> &mut egui::Visuals {
        &mut self.style.egui_style.visuals
    }

    /// Returns the line height for a text style.
    #[must_use]
    pub fn text_style_height(&self, style: &UiTextStyle) -> f32 {
        self.measure_text("M", style, f32::INFINITY).y
    }

    /// Returns the item spacing for this builder.
    #[must_use]
    pub fn spacing(&self) -> Spacing {
        self.layout.spacing()
    }

    /// Returns the item spacing mutably.
    pub fn spacing_mut(&mut self) -> &mut Spacing {
        self.layout.spacing_mut()
    }

    /// Replaces the item spacing.
    pub fn set_spacing(&mut self, spacing: Spacing) {
        self.layout.set_spacing(spacing);
    }

    /// Returns the current layout direction and alignment.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        self.layout.layout()
    }

    /// Returns the current clip rectangle.
    #[must_use]
    pub fn clip_rect(&self) -> Rect {
        self.clip_rect
    }

    /// Replaces the clip rectangle.
    pub fn set_clip_rect(&mut self, rect: Rect) {
        self.clip_rect = rect;
    }

    /// Intersects the clip rectangle with `rect`.
    pub fn shrink_clip_rect(&mut self, rect: Rect) {
        self.clip_rect = self.clip_rect.intersect(rect);
    }

    /// Resets the inherited style to the default theme.
    pub fn reset_style(&mut self) {
        self.style = UiStyle::default();
    }

    /// Requests that the containing window or menu close.
    pub fn close(&mut self) {
        self.close_requested = true;
    }

    /// Requests that the containing menu close.
    pub fn close_menu(&mut self) {
        self.close_menu_requested = true;
    }

    /// Returns whether this builder requested a close.
    #[must_use]
    pub fn should_close(&self) -> bool {
        self.close_requested
    }

    /// Returns whether a parent should close this builder.
    #[must_use]
    pub fn will_parent_close(&self) -> bool {
        self.close_requested || self.close_menu_requested
    }

    /// Marks this builder as a sizing pass.
    pub fn set_sizing_pass(&mut self) {
        self.sizing_pass = true;
    }

    /// Returns whether this builder is a sizing pass.
    #[must_use]
    pub fn is_sizing_pass(&self) -> bool {
        self.sizing_pass
    }

    /// Sets the row height used for wrapped rows.
    pub fn set_row_height(&mut self, height: f32) {
        self.spacing_mut().item_spacing.y = height;
    }

    /// Requests that a scroll container bring `rect` into view.
    pub fn scroll_to_rect(&mut self, rect: Rect, align: Option<Align>) {
        self.scroll_to = Some((rect, align));
    }

    /// Requests that a scroll container bring the current content rect into view.
    pub fn scroll_to_cursor(&mut self, align: Option<Align>) {
        let rect = self.min_rect();
        self.scroll_to = Some((rect, align));
    }

    /// Requests a relative scroll by `delta`.
    pub fn scroll_with_delta(&mut self, delta: Vec2) {
        self.scroll_delta += delta;
    }

    /// Animated variant of [`Self::scroll_to_rect`].
    pub fn scroll_to_rect_animation(
        &mut self,
        rect: Rect,
        align: Option<Align>,
        _animation: egui::style::ScrollAnimation,
    ) {
        self.scroll_to_rect(rect, align);
    }

    /// Animated variant of [`Self::scroll_to_cursor`].
    pub fn scroll_to_cursor_animation(
        &mut self,
        align: Option<Align>,
        _animation: egui::style::ScrollAnimation,
    ) {
        self.scroll_to_cursor(align);
    }

    /// Animated variant of [`Self::scroll_with_delta`].
    pub fn scroll_with_delta_animation(
        &mut self,
        delta: Vec2,
        _animation: egui::style::ScrollAnimation,
    ) {
        self.scroll_with_delta(delta);
    }

    pub(crate) fn take_scroll_request(&mut self) -> Option<(Rect, Option<Align>)> {
        self.scroll_to.take()
    }

    pub(crate) fn take_scroll_delta(&mut self) -> Vec2 {
        std::mem::take(&mut self.scroll_delta)
    }

    /// Adds a drag source carrying a serializable payload.
    pub fn dnd_drag_source<P: Serialize>(
        &mut self,
        id: impl Into<String>,
        payload: &P,
        build: impl FnOnce(&mut UiBuilder),
    ) -> Response {
        let id = id.into();
        let mut child = self.child();
        build(&mut child);
        let response = self.add_with_response(child, id);
        if response.drag_started()
            && let Ok(bytes) = bitcode::serialize(payload)
        {
            self.actions.push(UiAction {
                id: response.id.clone(),
                payload: Some(bytes.clone()),
            });
            self.input.drag_payload = Some(bytes);
        }
        response
    }

    /// Adds a drop zone and returns the dropped payload, if any.
    pub fn dnd_drop_zone(
        &mut self,
        id: impl Into<String>,
        build: impl FnOnce(&mut UiBuilder),
    ) -> (Response, Option<Vec<u8>>) {
        let mut child = self.child();
        build(&mut child);
        let response = self.add_with_response(child, id);
        if response.hovered() && self.input.drag_payload.is_some() {
            self.set_cursor_icon(crate::UiCursor::Grab);
        }
        let payload = if response.clicked() {
            self.input.drag_payload.clone()
        } else {
            None
        };
        (response, payload)
    }

    /// Takes the serialized payload currently being dragged.
    pub fn take_dnd_payload(&mut self) -> Option<Vec<u8>> {
        self.input.drag_payload.take()
    }

    /// Returns a stable id derived from `salt`.
    #[must_use]
    pub fn auto_id_with(&self, salt: impl std::fmt::Display) -> String {
        format!("{}.{}", self.id, salt)
    }

    /// Returns a persistent id derived from `salt`.
    #[must_use]
    pub fn make_persistent_id(&self, salt: impl std::fmt::Display) -> String {
        self.auto_id_with(salt)
    }

    /// Returns an id unique within this builder.
    #[must_use]
    pub fn unique_id(&self) -> String {
        format!("{}.unique.{}", self.id, self.auto_id)
    }

    /// Advances the automatic id counter.
    pub fn skip_ahead_auto_ids(&mut self, count: usize) {
        self.auto_id = self.auto_id.wrapping_add(count as u64);
    }

    /// Adds space along the current main layout direction.
    pub fn add_space(&mut self, amount: f32) {
        let size = if self.layout().main_dir.is_vertical() {
            Vec2::new(0.0, amount)
        } else {
            Vec2::new(amount, 0.0)
        };
        self.spacer(size);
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

    /// Takes pending platform window commands.
    pub fn take_viewport_commands(&mut self) -> Vec<UiViewportCommand> {
        std::mem::take(&mut self.viewport_commands)
    }

    /// Requests a platform window command from the host.
    pub fn request_viewport(&mut self, command: UiViewportCommand) {
        self.viewport_commands.push(command);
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
                payload: None,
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
            viewport_commands: Vec::new(),
            min_size: None,
            fixed_size: None,
            surface: None,
            style: self.style.clone(),
            auto_id: 0,
            close_requested: false,
            close_menu_requested: false,
            sizing_pass: self.sizing_pass,
            scroll_to: None,
            scroll_delta: Vec2::ZERO,
        }
    }

    /// Creates a child that inherits this builder's input, style, and actions
    /// but lays out from a zero origin, for use with [`Self::add_at`].
    #[must_use]
    pub fn child_at_origin(&self, size: Vec2) -> Self {
        let mut child = self.child();
        child.layout = LayoutUi::new(
            Rect::from_min_size(Pos2::ZERO, size),
            *self.layout.layout(),
            self.layout.spacing(),
        );
        child.clip_rect = Rect::from_min_size(Pos2::ZERO, size);
        child
    }

    /// Adds a prebuilt child at an absolute rect without advancing the
    /// parent's layout cursor.
    pub fn add_at(&mut self, rect: Rect, mut child: Self) -> Response {
        let overlay_start = self.overlays.len();
        self.merge_child_metadata(&mut child);
        let (node, size) = child.finish_with_size();
        self.overlays.push(UiNode::overlay(
            rect,
            node.with_size(SizePolicy::fixed(size)),
        ));
        for overlay in &mut self.overlays[overlay_start + 1..] {
            if let UiKind::Overlay {
                rect: overlay_rect, ..
            } = &mut overlay.kind
            {
                *overlay_rect = overlay_rect.translate(rect.min.to_vec2());
            }
        }
        let id = self.next_auto_id();
        self.passive_response(id, rect)
    }

    /// Adds a widget or child builder and advances the parent cursor.
    pub fn add<W: Widget>(&mut self, widget: W) -> Response {
        widget.ui(self)
    }

    /// Adds a widget with a temporary enabled state.
    pub fn add_enabled<W: Widget>(&mut self, enabled: bool, widget: W) -> Response {
        let previous = self.is_enabled();
        self.set_enabled(enabled);
        let response = widget.ui(self);
        self.set_enabled(previous);
        response
    }

    /// Adds a widget with a temporary visibility state.
    pub fn add_visible<W: Widget>(&mut self, visible: bool, widget: W) -> Response {
        let previous = self.is_visible();
        self.set_visible(visible);
        let response = widget.ui(self);
        self.set_visible(previous);
        response
    }

    /// Adds a widget constrained to `max_size`.
    pub fn add_sized<W: Widget>(&mut self, max_size: impl Into<Vec2>, widget: W) -> Response {
        let mut child = self.child_sized(max_size.into());
        let response = widget.ui(&mut child);
        self.add(child);
        response
    }

    /// Places a widget at `max_rect` and advances the parent cursor.
    pub fn place<W: Widget>(&mut self, max_rect: Rect, widget: W) -> Response {
        let mut child = self.child_at(max_rect);
        let response = widget.ui(&mut child);
        self.add(child);
        response
    }

    /// Puts a widget at `rect` without advancing the parent cursor.
    pub fn put<W: Widget>(&mut self, rect: Rect, widget: W) -> Response {
        let mut child = self.child_at(rect);
        let response = widget.ui(&mut child);
        self.overlay(child, rect);
        response
    }

    /// Merges a child builder and returns the interaction response for its rect.
    pub fn add_with_response(&mut self, mut child: Self, id: impl Into<String>) -> Response {
        let overlay_start = self.overlays.len();
        self.merge_child_metadata(&mut child);
        let (node, size) = child.finish_with_size();
        let rect = self.add_node(node, size);
        // Overlays created inside the child are in child-local coordinates.
        // Translate them into the parent's coordinate space now that the
        // child's placement is known.
        for overlay in &mut self.overlays[overlay_start..] {
            if let UiKind::Overlay {
                rect: overlay_rect, ..
            } = &mut overlay.kind
            {
                *overlay_rect = overlay_rect.translate(rect.min.to_vec2());
            }
        }
        self.widget_response(id.into(), rect)
    }

    /// Adds a prebuilt horizontal scroll viewport and merges the content's
    /// frame metadata back into this builder.
    pub fn add_horizontal_scroll_area(
        &mut self,
        mut content: Self,
        id: impl Into<String>,
        offset: Vec2,
        viewport: Option<Vec2>,
    ) -> Response {
        self.merge_child_metadata(&mut content);
        let node = UiNode::scroll_with(Axis::Horizontal, offset, viewport, content.finish());
        let rect = self.push(node);
        self.passive_response(id.into(), rect)
    }

    /// Adds a prebuilt vertical scroll viewport and merges the content's frame
    /// metadata (actions, focus, text state, cursor, metrics) back into this builder.
    pub fn add_vertical_scroll_area(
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
        self.viewport_commands.append(&mut child.viewport_commands);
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
        self.close_requested |= child.close_requested;
        self.close_menu_requested |= child.close_menu_requested;
        if child.scroll_to.is_some() {
            self.scroll_to = child.scroll_to;
        }
        self.scroll_delta += child.scroll_delta;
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
            viewport_commands: Vec::new(),
            min_size: None,
            fixed_size: None,
            surface: None,
            style: self.style.clone(),
            auto_id: 0,
            close_requested: false,
            close_menu_requested: false,
            sizing_pass: self.sizing_pass,
            scroll_to: None,
            scroll_delta: Vec2::ZERO,
        }
    }

    /// Adds an overlay child painted above the normal flow at `rect`.
    pub fn overlay(&mut self, child: Self, rect: Rect) {
        self.overlay_with_layer(child, rect, crate::ui_layout::UiLayer::Overlay);
    }

    /// Adds an overlay in an explicit paint layer at `rect`.
    pub fn overlay_with_layer(
        &mut self,
        mut child: Self,
        rect: Rect,
        layer: crate::ui_layout::UiLayer,
    ) {
        self.viewport_commands.append(&mut child.viewport_commands);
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
        self.overlays
            .push(UiNode::overlay_with_layer(rect, child.finish(), layer));
    }

    /// Adds an overlay child and returns its interaction response.
    pub fn overlay_with_response(
        &mut self,
        mut child: Self,
        rect: Rect,
        id: impl Into<String>,
    ) -> Response {
        self.viewport_commands.append(&mut child.viewport_commands);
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
        self.widget_response(id.into(), rect)
    }

    /// Creates a column child builder at the current layout point.
    #[must_use]
    pub fn column(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::new(Vec2::new(0.0, gap)),
            ContainerKind::Column {
                gap,
                padding,
                reverse: false,
            },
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
                reverse: false,
                wrap: false,
            },
        )
    }

    /// Creates a visually centered row for non-interactive child content.
    ///
    /// Child hit rects are not corrected by the scene pass, so interactive
    /// children must use [`Self::row`] or [`Self::row_centered`] instead.
    #[must_use]
    pub fn row_centered_visual(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::Center),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: true,
                reverse: false,
                wrap: false,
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
                reverse: false,
                wrap: false,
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

    /// Creates equally sized columns.
    #[must_use]
    pub fn columns(&self, columns: usize, gap: f32) -> Self {
        self.container_builder(
            Layout::top_down(Align::LEFT),
            Spacing::default(),
            ContainerKind::Columns { columns, gap },
        )
    }

    /// Creates equally sized columns with a compile-time column count.
    #[must_use]
    pub fn columns_const<const NUM_COL: usize>(&self, gap: f32) -> Self {
        self.columns(NUM_COL, gap)
    }

    /// Creates a vertical child builder.
    #[must_use]
    pub fn vertical(&self, gap: f32, padding: Padding) -> Self {
        self.column(gap, padding)
    }

    /// Creates a horizontal child builder.
    #[must_use]
    pub fn horizontal(&self, gap: f32, padding: Padding) -> Self {
        self.row(gap, padding)
    }

    /// Creates a horizontal row whose children are vertically centered.
    #[must_use]
    pub fn horizontal_centered(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::Center),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: true,
                reverse: false,
                wrap: false,
            },
        )
    }

    /// Creates a top-aligned horizontal child builder.
    #[must_use]
    pub fn horizontal_top(&self, gap: f32, padding: Padding) -> Self {
        self.row(gap, padding)
    }

    /// Creates a horizontal child builder that wraps onto new rows.
    #[must_use]
    pub fn horizontal_wrapped(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::left_to_right(Align::TOP).with_main_wrap(true),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: false,
                reverse: false,
                wrap: true,
            },
        )
    }

    /// Creates a right-to-left horizontal child builder.
    #[must_use]
    pub fn right_to_left(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::right_to_left(Align::TOP),
            Spacing::new(Vec2::new(gap, 0.0)),
            ContainerKind::Row {
                gap,
                padding,
                centered: false,
                reverse: true,
                wrap: false,
            },
        )
    }

    /// Creates a bottom-to-top vertical child builder.
    #[must_use]
    pub fn bottom_up(&self, gap: f32, padding: Padding) -> Self {
        self.container_builder(
            Layout::bottom_up(Align::LEFT),
            Spacing::new(Vec2::new(0.0, gap)),
            ContainerKind::Column {
                gap,
                padding,
                reverse: true,
            },
        )
    }

    /// Creates an indented vertical child builder.
    #[must_use]
    pub fn indent(&self, amount: f32, gap: f32, padding: Padding) -> Self {
        let padding = Padding {
            left: padding.left + amount,
            ..padding
        };
        self.column(gap, padding)
    }

    /// Creates a vertically laid out child constrained to `max_width` and
    /// centered in the available width.
    #[must_use]
    pub fn centered(&self, max_width: f32, gap: f32, padding: Padding) -> Self {
        let available = self.layout.available_rect_before_wrap();
        let width = max_width.clamp(0.0, available.width());
        let outer = Rect::from_min_size(
            Pos2::new(available.center().x - width * 0.5, available.min.y),
            Vec2::new(width, available.height()),
        );
        let inner = Rect::from_min_size(
            outer.min + Vec2::new(padding.left, padding.top),
            (outer.size() - padding.size()).max(Vec2::ZERO),
        );
        let mut child = self.column(gap, padding);
        child.layout = LayoutUi::new(
            inner,
            Layout::top_down(Align::Center),
            Spacing::new(Vec2::new(0.0, gap)),
        );
        child.clip_rect = self.clip_rect.intersect(inner);
        child
    }

    /// Creates a centered vertical child whose children are justified across
    /// the available width.
    #[must_use]
    pub fn centered_and_justified(&self, gap: f32, padding: Padding) -> Self {
        let mut child = self.column(gap, padding);
        let rect = child.layout.max_rect();
        child.layout = LayoutUi::new(
            rect,
            Layout::top_down_justified(Align::Center),
            Spacing::new(Vec2::new(0.0, gap)),
        );
        child
    }

    /// Creates a vertically centered child.
    #[must_use]
    pub fn vertical_centered(&self, gap: f32, padding: Padding) -> Self {
        let mut child = self.column(gap, padding);
        let rect = child.layout.max_rect();
        child.layout = LayoutUi::new(
            rect,
            Layout::top_down(Align::Center),
            Spacing::new(Vec2::new(0.0, gap)),
        );
        child
    }

    /// Creates a vertically centered and justified child.
    #[must_use]
    pub fn vertical_centered_justified(&self, gap: f32, padding: Padding) -> Self {
        self.centered_and_justified(gap, padding)
    }

    /// Creates a child with an explicit maximum size.
    #[must_use]
    pub fn allocate_ui(&self, size: Vec2) -> Self {
        self.child_sized(size)
    }

    /// Alias for [`Self::allocate_ui`].
    #[must_use]
    pub fn allocate_new_ui(&self, size: Vec2) -> Self {
        self.allocate_ui(size)
    }

    /// Creates a child rooted at an explicit rectangle.
    #[must_use]
    pub fn allocate_ui_at_rect(&self, rect: Rect) -> Self {
        self.child_at(rect)
    }

    /// Creates a child with an explicit maximum size and layout.
    #[must_use]
    pub fn allocate_ui_with_layout(&self, size: Vec2, layout: Layout, spacing: Spacing) -> Self {
        let rect = self.layout.available_rect_before_wrap();
        let rect = Rect::from_min_size(rect.min, size.min(rect.size()));
        let mut child = self.child_at(rect);
        child.layout = LayoutUi::new(rect, layout, spacing);
        child
    }

    /// Alias for [`Self::child`].
    #[must_use]
    pub fn child_ui(&self) -> Self {
        self.child()
    }

    /// Alias for [`Self::child`] that ignores an id source.
    #[must_use]
    pub fn child_ui_with_id_source(&self, _id_source: impl std::fmt::Display) -> Self {
        self.child()
    }

    /// Alias for [`Self::interact`] over the whole available rectangle.
    pub fn interact_bg(&mut self, sense: Sense) -> Response {
        let rect = self.available_rect_before_wrap();
        self.allocate_rect(rect, sense)
    }

    /// Creates a child builder with an explicit layout and spacing.
    #[must_use]
    pub fn child_with_layout(&self, layout: Layout, spacing: Spacing) -> Self {
        let container = if layout.main_dir.is_vertical() {
            ContainerKind::Column {
                gap: spacing.item_spacing.y,
                padding: Padding::ZERO,
                reverse: layout.main_dir == Direction::BottomUp,
            }
        } else {
            ContainerKind::Row {
                gap: spacing.item_spacing.x,
                padding: Padding::ZERO,
                centered: false,
                reverse: layout.main_dir == Direction::RightToLeft,
                wrap: layout.main_wrap,
            }
        };
        self.container_builder(layout, spacing, container)
    }

    /// Creates a framed group child builder.
    #[must_use]
    pub fn group(&self) -> Self {
        let theme = self.style.theme;
        let style = SurfaceStyle::plain()
            .with_fill(theme.panel)
            .with_stroke(theme.grid, 1.0)
            .with_corner(6.0)
            .with_padding(Padding::same(6.0))
            .with_gap(4.0);
        self.styled_column(style)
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
            viewport_commands: Vec::new(),
            min_size: None,
            fixed_size: None,
            surface: None,
            style: self.style.clone(),
            auto_id: 0,
            close_requested: false,
            close_menu_requested: false,
            sizing_pass: self.sizing_pass,
            scroll_to: None,
            scroll_delta: Vec2::ZERO,
        }
    }

    /// Returns the maximum rectangle available to this builder.
    #[must_use]
    pub fn max_rect(&self) -> Rect {
        self.layout.max_rect()
    }

    /// Returns the rectangle available for the next child before wrapping.
    #[must_use]
    pub fn available_rect_before_wrap(&self) -> Rect {
        self.layout.available_rect_before_wrap()
    }

    /// Returns the size available for the next child before wrapping.
    #[must_use]
    pub fn available_size_before_wrap(&self) -> Vec2 {
        self.layout.available_size_before_wrap()
    }

    /// Returns the available width before wrapping.
    #[must_use]
    pub fn available_width(&self) -> f32 {
        self.available_size_before_wrap().x
    }

    /// Returns the available height before wrapping.
    #[must_use]
    pub fn available_height(&self) -> f32 {
        self.available_size_before_wrap().y
    }

    /// Returns the current content size.
    #[must_use]
    pub fn min_size(&self) -> Vec2 {
        self.min_rect().size()
    }

    /// Sets both the minimum and maximum width.
    pub fn set_width(&mut self, width: f32) {
        self.set_min_width(width);
        self.set_max_width(width);
    }

    /// Sets both the minimum and maximum height.
    pub fn set_height(&mut self, height: f32) {
        self.set_min_height(height);
        self.set_max_height(height);
    }

    /// Sets the minimum width.
    pub fn set_min_width(&mut self, width: f32) {
        self.layout.set_min_width(width);
    }

    /// Sets the minimum height.
    pub fn set_min_height(&mut self, height: f32) {
        self.layout.set_min_height(height);
    }

    /// Sets the maximum width.
    pub fn set_max_width(&mut self, width: f32) {
        self.layout.set_max_width(width);
    }

    /// Sets the maximum height.
    pub fn set_max_height(&mut self, height: f32) {
        self.layout.set_max_height(height);
    }

    /// Sets the width range.
    pub fn set_width_range(&mut self, range: impl Into<egui::Rangef>) {
        let range = range.into();
        self.set_min_width(range.min);
        self.set_max_width(range.max);
    }

    /// Sets the height range.
    pub fn set_height_range(&mut self, range: impl Into<egui::Rangef>) {
        let range = range.into();
        self.set_min_height(range.min);
        self.set_max_height(range.max);
    }

    /// Shrinks the maximum width to the current content width.
    pub fn shrink_width_to_current(&mut self) {
        self.set_max_width(self.min_rect().width());
    }

    /// Shrinks the maximum height to the current content height.
    pub fn shrink_height_to_current(&mut self) {
        self.set_max_height(self.min_rect().height());
    }

    /// Expands the builder bounds to include `rect`.
    pub fn expand_to_include_rect(&mut self, rect: Rect) {
        self.layout.expand_to_include_rect(rect);
    }

    /// Expands the builder bounds to include `x`.
    pub fn expand_to_include_x(&mut self, x: f32) {
        self.layout.expand_to_include_x(x);
    }

    /// Expands the builder bounds to include `y`.
    pub fn expand_to_include_y(&mut self, y: f32) {
        self.layout.expand_to_include_y(y);
    }

    /// Ends the current row and moves to the next line.
    pub fn end_row(&mut self) {
        self.layout.end_row();
    }

    /// Advances the layout cursor after an externally placed rectangle.
    pub fn advance_cursor_after_rect(&mut self, rect: Rect) {
        self.layout.advance_cursor_after_rect(rect);
    }

    /// Returns whether `rect` intersects the current clip rectangle.
    #[must_use]
    pub fn is_rect_visible(&self, rect: Rect) -> bool {
        self.clip_rect.intersects(rect)
    }

    /// Returns whether the pointer is inside `rect`.
    #[must_use]
    pub fn rect_contains_pointer(&self, rect: Rect) -> bool {
        self.input
            .pointer_pos
            .is_some_and(|pointer| rect.contains(pointer))
    }

    /// Returns whether the pointer is inside this builder's maximum rectangle.
    #[must_use]
    pub fn ui_contains_pointer(&self) -> bool {
        self.rect_contains_pointer(self.max_rect())
    }

    /// Returns the interaction response for the whole builder rectangle.
    pub fn response(&mut self) -> Response {
        let rect = self.max_rect();
        let id = self.next_auto_id();
        self.passive_response(id, rect)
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

    /// Returns the most recently added node mutably, if any.
    pub(crate) fn nodes_last_mut(&mut self) -> Option<&mut UiNode> {
        self.nodes.last_mut()
    }

    /// Adds a raw widget node and returns its placed rectangle.
    pub fn add_widget(&mut self, node: UiNode) -> Rect {
        self.push(node)
    }

    /// Adds a raw widget node and returns its interaction response.
    pub fn add_widget_with_response(&mut self, node: UiNode, id: impl Into<String>) -> Response {
        let rect = self.push(node);
        self.widget_response(id.into(), rect)
    }

    pub fn set_last_text_edit_hovered(&mut self, hovered: bool) {
        if let Some(node) = self.nodes.last_mut()
            && let crate::ui_layout::UiKind::TextEdit {
                hovered: node_hovered,
                ..
            } = &mut node.kind
        {
            *node_hovered = hovered;
        }
    }

    pub fn translate_layout(&mut self, delta: Vec2) {
        self.layout.translate(delta);
        self.clip_rect = self.clip_rect.translate(delta);
    }

    /// Returns the position where the next widget will be placed.
    #[must_use]
    pub fn next_widget_position(&self) -> Pos2 {
        self.layout.next_widget_position()
    }

    pub fn layout_origin(&self) -> Pos2 {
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

    /// Adds a label with the inherited body text style.
    pub fn label(&mut self, text: impl Into<String>) {
        self.label_with_style(text, self.style.body.clone());
    }

    /// Adds a label with an explicit text style.
    pub fn label_with_style(&mut self, text: impl Into<String>, style: UiTextStyle) {
        let truncate = self.wrap_mode() == TextWrapMode::Truncate;
        self.push(UiNode::label_with_style(text, style).truncated(truncate));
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
        let style = self.style.button.clone();
        let enabled = self.style.enabled;
        self.button_with_style(text.clone(), text, style, enabled)
    }

    /// Adds a button with an explicit stable id.
    pub fn button_with_id(&mut self, id: impl Into<String>, text: impl Into<String>) -> Response {
        let style = self.style.button.clone();
        let enabled = self.style.enabled;
        self.button_with_style(id, text, style, enabled)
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
        let appearance = button_appearance(
            &self.style.egui_style,
            ButtonState {
                enabled,
                ..ButtonState::default()
            },
        );
        let truncate = self.wrap_mode() == TextWrapMode::Truncate;
        let rect = self.push(
            UiNode::button_with_style(id.clone(), text.clone(), style, appearance, enabled)
                .truncated(truncate),
        );
        self.record_widget_info(WidgetInfo {
            id: id.clone(),
            widget_type: WidgetType::Button,
            label: Some(text),
            enabled,
            selected: None,
        });
        let response = self.widget_response(id, rect);
        let response = self.keyboard_activate(response);
        let active = response.pressed || (response.dragged && response.hovered);
        let final_appearance = button_appearance(
            &self.style.egui_style,
            ButtonState {
                enabled,
                hovered: response.hovered,
                active,
                selected: false,
                focused: response.focused,
                clicked: response.clicked,
            },
        );
        if let Some(node) = self.nodes.last_mut()
            && let UiKind::Button {
                hovered,
                active,
                appearance,
                ..
            } = &mut node.kind
        {
            *hovered = response.hovered;
            *active = response.pressed || (response.dragged && response.hovered);
            *appearance = final_appearance;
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
        let style = self.style.button.clone();
        self.record_widget_info(WidgetInfo {
            id: id.clone(),
            widget_type: WidgetType::Button,
            label: Some(text.clone()),
            enabled: true,
            selected: Some(selected),
        });
        let appearance = button_appearance(
            &self.style.egui_style,
            ButtonState {
                enabled: true,
                selected,
                ..ButtonState::default()
            },
        );
        let truncate = self.wrap_mode() == TextWrapMode::Truncate;
        let rect = self.push(
            UiNode::button_with_style(id.clone(), text, style, appearance, true)
                .truncated(truncate),
        );
        if let Some(node) = self.nodes.last_mut()
            && let UiKind::Button {
                selected: node_selected,
                ..
            } = &mut node.kind
        {
            *node_selected = selected;
        }
        let response = self.widget_response(id, rect);
        let response = self.keyboard_activate(response);
        let active = response.pressed || (response.dragged && response.hovered);
        let final_appearance = button_appearance(
            &self.style.egui_style,
            ButtonState {
                enabled: true,
                hovered: response.hovered,
                active,
                selected,
                focused: response.focused,
                clicked: response.clicked,
            },
        );
        if let Some(node) = self.nodes.last_mut()
            && let UiKind::Button { appearance, .. } = &mut node.kind
        {
            *appearance = final_appearance;
        }
        response
    }

    /// Allocates a widget area and returns its interaction response.
    pub fn interact(&mut self, id: impl Into<String>, size: Vec2) -> Response {
        let id = id.into();
        let rect = self.push(UiNode::spacer(size));
        self.widget_response(id, rect)
    }

    /// Allocates a widget area with an explicit interaction sense.
    pub fn interact_with_sense(
        &mut self,
        id: impl Into<String>,
        size: Vec2,
        sense: Sense,
    ) -> Response {
        let id = id.into();
        let rect = self.push(UiNode::spacer(size));
        self.response_with_sense(id, rect, sense)
    }

    /// Allocates space and returns its generated id and rectangle.
    pub fn allocate_space(&mut self, desired_size: Vec2) -> (String, Rect) {
        let id = self.next_auto_id();
        let rect = self.layout.allocate_space(desired_size);
        (id, rect)
    }

    /// Creates a response for an explicit rectangle without advancing layout.
    pub fn interact_at(&mut self, id: impl Into<String>, rect: Rect, sense: Sense) -> Response {
        let id = id.into();
        self.response_with_sense(id, rect, sense)
    }

    /// Allocates an exact size and returns its rectangle and response.
    pub fn allocate_exact_size(&mut self, desired_size: Vec2, sense: Sense) -> (Rect, Response) {
        let (id, frame_rect) = self.allocate_space(desired_size);
        let rect = self.layout.align_size_within_rect(desired_size, frame_rect);
        let response = self.response_with_sense(id, rect, sense);
        (rect, response)
    }

    /// Allocates at least `desired_size` and returns its rectangle and response.
    pub fn allocate_at_least(&mut self, desired_size: Vec2, sense: Sense) -> (Rect, Response) {
        let (id, rect) = self.allocate_space(desired_size);
        let response = self.response_with_sense(id, rect, sense);
        (rect, response)
    }

    /// Allocates an exact size and returns its response.
    pub fn allocate_response(&mut self, desired_size: Vec2, sense: Sense) -> Response {
        self.allocate_exact_size(desired_size, sense).1
    }

    /// Allocates an explicit rectangle and returns its response.
    pub fn allocate_rect(&mut self, rect: Rect, sense: Sense) -> Response {
        self.layout.advance_cursor_after_rect(rect);
        let id = self.next_auto_id();
        self.response_with_sense(id, rect, sense)
    }

    /// Allocates a rectangle and returns its response and a painter anchored to
    /// that rectangle.
    pub fn allocate_painter(
        &mut self,
        desired_size: Vec2,
        sense: Sense,
    ) -> (Response, UiPainter<'_>) {
        let (rect, response) = self.allocate_exact_size(desired_size, sense);
        let painter = self.painter_at(rect);
        (response, painter)
    }

    /// Returns a new automatic widget id.
    pub fn next_auto_id(&mut self) -> String {
        let id = format!("{}.auto.{}", self.id, self.auto_id);
        self.auto_id = self.auto_id.wrapping_add(1);
        id
    }

    /// Adds a separator spanning the current available width or height.
    pub fn separator(&mut self) -> Response {
        let horizontal = !self.layout().main_dir.is_horizontal();
        let available = self.layout.available_size_before_wrap();
        let spacing = 6.0;
        let stroke = self
            .style
            .egui_style
            .visuals
            .widgets
            .noninteractive
            .bg_stroke;
        let size = if horizontal {
            Vec2::new(available.x, spacing)
        } else {
            Vec2::new(spacing, available.y)
        };
        let points = if horizontal {
            vec![
                Pos2::new(0.0, spacing * 0.5),
                Pos2::new(size.x, spacing * 0.5),
            ]
        } else {
            vec![
                Pos2::new(spacing * 0.5, 0.0),
                Pos2::new(spacing * 0.5, size.y),
            ]
        };
        let id = self.next_auto_id();
        let rect = self.push(UiNode::shape(
            UiShape::Line {
                points,
                color: ui_color_from_egui(stroke.color),
                width: stroke.width,
            },
            size,
        ));
        self.passive_response(id, rect)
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

    /// Pins the builder's returned size, so oversized children cannot push
    /// following widgets down. Children are still laid out and clipped by the
    /// builder's clip rect.
    pub fn set_fixed_size(&mut self, size: Vec2) {
        self.fixed_size = Some(size);
        self.min_size = Some(size);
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

    /// Paints a text run at `pos` without advancing layout.
    pub fn paint_text(&mut self, pos: Pos2, text: impl Into<String>, style: UiTextStyle) {
        let text = text.into();
        let size = self.measure_text(&text, &style, f32::INFINITY);
        let rect = Rect::from_min_size(pos, size);
        self.paint_nodes
            .push(UiNode::overlay(rect, UiNode::label_with_style(text, style)));
    }

    /// Paints an anchored text run without advancing layout and returns its
    /// rectangle.
    pub fn text(
        &mut self,
        pos: Pos2,
        anchor: Align2,
        text: impl Into<String>,
        style: UiTextStyle,
    ) -> Rect {
        let text = text.into();
        let size = self.measure_text(&text, &style, f32::INFINITY);
        let rect = anchor.anchor_size(pos, size);
        self.paint_nodes
            .push(UiNode::overlay(rect, UiNode::label_with_style(text, style)));
        rect
    }

    /// Paints a line segment without advancing layout.
    pub fn line_segment(&mut self, points: [Pos2; 2], stroke: (UiColor, f32)) {
        let size = Rect::from_two_pos(points[0], points[1]).size();
        self.paint_line(points.to_vec(), stroke.0, stroke.1, size);
    }

    /// Paints a horizontal line without advancing layout.
    pub fn hline(&mut self, x_min: f32, x_max: f32, y: f32, stroke: (UiColor, f32)) {
        self.line_segment([Pos2::new(x_min, y), Pos2::new(x_max, y)], stroke);
    }

    /// Paints a vertical line without advancing layout.
    pub fn vline(&mut self, x: f32, y_min: f32, y_max: f32, stroke: (UiColor, f32)) {
        self.line_segment([Pos2::new(x, y_min), Pos2::new(x, y_max)], stroke);
    }

    /// Paints an arrow without advancing layout.
    pub fn arrow(&mut self, rect: Rect, direction: Vec2, stroke: (UiColor, f32)) {
        let direction = direction.normalized();
        let start = if direction.x >= 0.0 {
            rect.left_center()
        } else {
            rect.right_center()
        };
        let end = if direction.x >= 0.0 {
            rect.right_center()
        } else {
            rect.left_center()
        };
        self.line_segment([start, end], stroke);
        let head = 8.0;
        let perpendicular = Vec2::new(-direction.y, direction.x) * head * 0.5;
        let back = end - direction * head;
        self.line_segment([end, back + perpendicular], stroke);
        self.line_segment([end, back - perpendicular], stroke);
    }

    /// Paints a filled circle without advancing layout.
    pub fn circle_filled(&mut self, center: Pos2, radius: f32, color: UiColor) {
        self.paint_circle(center, radius, Some(color), None, Vec2::splat(radius * 2.0));
    }

    /// Paints a stroked circle without advancing layout.
    pub fn circle_stroke(&mut self, center: Pos2, radius: f32, stroke: (UiColor, f32)) {
        self.paint_circle(
            center,
            radius,
            None,
            Some(stroke),
            Vec2::splat(radius * 2.0),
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
        let size = self.fixed_size.unwrap_or(
            (content_size + self.container.padding().size())
                .max(self.min_size.unwrap_or(Vec2::ZERO)),
        );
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
            ContainerKind::Column {
                gap,
                padding,
                reverse,
            } => UiNode::column(nodes)
                .with_gap(gap)
                .with_padding(padding)
                .with_reverse(reverse),
            ContainerKind::Row {
                gap,
                padding,
                centered,
                reverse,
                wrap,
            } => UiNode::row(nodes)
                .with_gap(gap)
                .with_padding(padding)
                .with_centered(centered)
                .with_reverse(reverse)
                .with_wrap(wrap),
            ContainerKind::Stack { padding } => UiNode::stack(nodes).with_padding(padding),
            ContainerKind::Grid { columns, spacing } => UiNode::grid(columns, spacing, nodes),
            ContainerKind::Columns { columns, gap } => UiNode::columns(columns, gap, nodes),
        };
        let node = if self.overlays.is_empty() && paint_nodes.is_empty() {
            flow
        } else {
            let mut overlays = self.overlays;
            overlays.sort_by_key(|node| match &node.kind {
                UiKind::Overlay { layer, .. } => *layer,
                _ => crate::ui_layout::UiLayer::Overlay,
            });
            let mut children = Vec::with_capacity(paint_nodes.len() + overlays.len() + 1);
            // Decorative paint nodes sit behind the flow layout and never consume space.
            children.extend(paint_nodes);
            children.push(flow);
            children.extend(overlays);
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
        let rect = if self.layout.layout().main_wrap {
            self.layout.allocate_space(size)
        } else {
            let rect = Rect::from_min_size(self.layout.next_widget_position(), size);
            self.layout.advance_cursor_after_rect(rect);
            rect
        };
        self.nodes.push(node.with_size(SizePolicy::fixed(size)));
        rect
    }

    fn pressed_pointer_button(&self) -> Option<PointerButton> {
        self.input
            .pointer_button_pressed
            .or_else(|| self.input.pointer_pressed.then_some(PointerButton::Primary))
    }

    fn released_pointer_button(&self) -> Option<PointerButton> {
        self.input.pointer_button_released.or_else(|| {
            self.input
                .pointer_released
                .then_some(PointerButton::Primary)
        })
    }

    fn double_clicked_pointer_button(&self) -> Option<PointerButton> {
        self.input.pointer_button_double_clicked.or_else(|| {
            self.input
                .pointer_double_clicked
                .then_some(PointerButton::Primary)
        })
    }

    fn down_pointer_button(&self) -> Option<PointerButton> {
        self.input
            .pointer_buttons_down
            .first()
            .copied()
            .or_else(|| self.input.pointer_down.then_some(PointerButton::Primary))
    }

    fn response_with_sense(&mut self, id: String, rect: Rect, sense: Sense) -> Response {
        let mut response = self.widget_response(id, rect);
        response.sense = sense;
        if !sense.click {
            response.pressed = false;
            response.released = false;
            response.clicked = false;
            response.double_clicked = false;
            response.secondary_clicked = false;
            response.middle_clicked = false;
            response.clicked_button = None;
        }
        if !sense.drag {
            response.drag_started = false;
            response.dragged = false;
            response.drag_stopped = false;
            response.drag_delta = Vec2::ZERO;
            response.pointer_button_down_on = None;
        }
        if !sense.focusable {
            response.focused = false;
            response.gained_focus = false;
            response.lost_focus = false;
        }
        response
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
            double_clicked: hovered && self.input.pointer_double_clicked,
            secondary_clicked: false,
            middle_clicked: false,
            clicked_button: None,
            changed: false,
            gained_focus: false,
            lost_focus: false,
            pointer_button_down_on: None,
            interact_pointer_pos: None,
            hover_pos: self.input.pointer_pos.filter(|_| hovered),
            enabled: self.style.enabled && self.style.visible,
            sense: Sense::HOVER,
        }
    }

    fn widget_response(&mut self, id: String, rect: Rect) -> Response {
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
        let clicked = released && active;
        let clicked_button = if clicked {
            self.released_pointer_button()
                .or_else(|| self.pressed_pointer_button())
        } else {
            None
        };
        let double_clicked = hovered && self.double_clicked_pointer_button().is_some();
        let pointer_button_down_on = if active {
            self.down_pointer_button()
        } else {
            None
        };
        let gained_focus = focused && self.input.previous_focus_id.as_deref() != Some(id.as_str());
        let lost_focus = !focused && self.input.previous_focus_id.as_deref() == Some(id.as_str());
        self.focusables.push(id.clone());
        if pressed {
            self.actions.push(UiAction {
                id: id.clone(),
                payload: None,
            });
            self.focus_request = Some(id.clone());
        }
        Response {
            id,
            rect,
            hovered,
            pressed,
            released,
            clicked,
            drag_started,
            dragged,
            drag_stopped,
            focused,
            drag_delta,
            double_clicked,
            secondary_clicked: clicked_button == Some(PointerButton::Secondary),
            middle_clicked: clicked_button == Some(PointerButton::Middle),
            clicked_button,
            changed: false,
            gained_focus,
            lost_focus,
            pointer_button_down_on,
            interact_pointer_pos: self.input.pointer_press_origin.or(if active {
                self.input.pointer_pos
            } else {
                None
            }),
            hover_pos: self.input.pointer_pos.filter(|_| hovered),
            enabled: self.style.enabled && self.style.visible,
            sense: Sense::CLICK_AND_DRAG,
        }
    }
}

/// Painter-style access to a builder's non-layout drawing primitives.
pub struct UiPainter<'a> {
    ui: &'a mut UiBuilder,
    offset: Vec2,
}

impl UiBuilder {
    /// Returns a painter that draws at the builder's coordinate origin.
    pub fn painter(&mut self) -> UiPainter<'_> {
        UiPainter {
            ui: self,
            offset: Vec2::ZERO,
        }
    }

    /// Returns a painter offset to `rect.min`.
    pub fn painter_at(&mut self, rect: Rect) -> UiPainter<'_> {
        UiPainter {
            ui: self,
            offset: rect.min.to_vec2(),
        }
    }
}

impl UiPainter<'_> {
    fn translate_rect(&self, rect: Rect) -> Rect {
        rect.translate(self.offset)
    }

    fn translate_pos(&self, pos: Pos2) -> Pos2 {
        pos + self.offset
    }

    /// Paints a filled rounded rectangle.
    pub fn rect_filled(&mut self, rect: Rect, corner: f32, color: UiColor) {
        let rect = self.translate_rect(rect);
        self.ui.paint_rect_filled(rect, color, corner);
    }

    /// Paints a stroked rounded rectangle.
    pub fn rect_stroke(&mut self, rect: Rect, corner: f32, stroke: (UiColor, f32)) {
        let rect = self.translate_rect(rect);
        self.ui.paint_rect_stroke(rect, stroke.0, stroke.1, corner);
    }

    /// Paints a filled and/or stroked rounded rectangle.
    pub fn rect(
        &mut self,
        rect: Rect,
        corner: f32,
        fill: Option<UiColor>,
        stroke: Option<(UiColor, f32)>,
    ) {
        let rect = self.translate_rect(rect);
        self.ui.paint_rect(rect, fill, stroke, corner);
    }

    /// Paints a filled circle.
    pub fn circle_filled(&mut self, center: Pos2, radius: f32, color: UiColor) {
        let center = self.translate_pos(center);
        self.ui.circle_filled(center, radius, color);
    }

    /// Paints a stroked circle.
    pub fn circle_stroke(&mut self, center: Pos2, radius: f32, stroke: (UiColor, f32)) {
        let center = self.translate_pos(center);
        self.ui.circle_stroke(center, radius, stroke);
    }

    /// Paints a line segment.
    pub fn line_segment(&mut self, points: [Pos2; 2], stroke: (UiColor, f32)) {
        let points = [self.translate_pos(points[0]), self.translate_pos(points[1])];
        self.ui.line_segment(points, stroke);
    }

    /// Paints a polyline.
    pub fn line(&mut self, points: Vec<Pos2>, stroke: (UiColor, f32)) {
        let points: Vec<Pos2> = points
            .into_iter()
            .map(|point| self.translate_pos(point))
            .collect();
        let mut bounds = Rect::NOTHING;
        for point in &points {
            bounds.extend_with(*point);
        }
        let size = bounds.size();
        self.ui.paint_line(points, stroke.0, stroke.1, size);
    }

    /// Paints a text run.
    pub fn text(
        &mut self,
        pos: Pos2,
        anchor: Align2,
        text: impl Into<String>,
        style: UiTextStyle,
    ) -> Rect {
        self.ui.text(self.translate_pos(pos), anchor, text, style)
    }

    /// Paints a host texture.
    pub fn image(&mut self, rect: Rect, key: impl Into<String>, tint: UiColor) {
        let rect = self.translate_rect(rect);
        self.ui.paint_image(rect, key, tint);
    }
}

impl UiBuilder {
    #[must_use]
    pub fn placed(self, available: Vec2) -> PlacedNode {
        self.scene(available).root
    }
}
