use emath::{Align, Pos2, Rect, Vec2, vec2};
use serde::{Deserialize, Serialize};

use super::layout::Layout;
use super::{LayoutUi, Spacing};

/// Layout axis for scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// Alignment of label text inside its allocated rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelAlign {
    /// Top-left aligned.
    #[default]
    TopLeft,
    /// Centered horizontally and vertically.
    Center,
    /// Left aligned, vertically centered.
    LeftCenter,
}

/// Box padding in points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Padding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Padding {
    pub const ZERO: Self = Self {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    };

    #[must_use]
    pub const fn new(left: f32, right: f32, top: f32, bottom: f32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }

    #[must_use]
    pub const fn same(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }

    #[must_use]
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            left: horizontal,
            right: horizontal,
            top: vertical,
            bottom: vertical,
        }
    }

    #[must_use]
    pub const fn horizontal(self) -> f32 {
        self.left + self.right
    }

    #[must_use]
    pub const fn vertical(self) -> f32 {
        self.top + self.bottom
    }

    #[must_use]
    pub const fn size(self) -> Vec2 {
        vec2(self.horizontal(), self.vertical())
    }
}

/// One axis sizing policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Length {
    #[default]
    Auto,
    Fixed(f32),
    Fill,
}

impl Length {
    fn resolve(self, content: f32, available: f32) -> f32 {
        match self {
            Self::Auto => content,
            Self::Fixed(value) => value,
            Self::Fill => available,
        }
    }
}

/// Width/height policy for a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SizePolicy {
    pub width: Length,
    pub height: Length,
}

impl SizePolicy {
    #[must_use]
    pub const fn auto() -> Self {
        Self {
            width: Length::Auto,
            height: Length::Auto,
        }
    }

    #[must_use]
    pub const fn fixed(size: Vec2) -> Self {
        Self {
            width: Length::Fixed(size.x),
            height: Length::Fixed(size.y),
        }
    }

    #[must_use]
    pub const fn fill() -> Self {
        Self {
            width: Length::Fill,
            height: Length::Fill,
        }
    }

    #[must_use]
    pub const fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub const fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    fn resolve(self, content: Vec2, available: Vec2) -> Vec2 {
        vec2(
            self.width.resolve(content.x, available.x),
            self.height.resolve(content.y, available.y),
        )
    }
}

/// Serialized RGBA color used by guest layout nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl UiColor {
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    pub const LIGHT_GRAY: Self = Self::rgb(220, 220, 220);
    pub const MUTED: Self = Self::rgb(150, 150, 150);

    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

impl Default for UiColor {
    fn default() -> Self {
        let color = crate::palette::TEXT_PRIMARY;
        Self::rgb(color.r(), color.g(), color.b())
    }
}

/// Font family used by guest text layout.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiFontFamily {
    #[default]
    Proportional,
    Monospace,
    Name(String),
}

/// Serializable font descriptor used by guest layout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiFont {
    pub family: UiFontFamily,
    pub size: f32,
}

impl UiFont {
    #[must_use]
    pub fn proportional(size: f32) -> Self {
        Self {
            family: UiFontFamily::Proportional,
            size,
        }
    }

    #[must_use]
    pub fn monospace(size: f32) -> Self {
        Self {
            family: UiFontFamily::Monospace,
            size,
        }
    }
}

impl Default for UiFont {
    fn default() -> Self {
        Self::proportional(12.5)
    }
}

/// Text font and color for a label or button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiTextStyle {
    pub font: UiFont,
    pub color: UiColor,
}

/// Guest text measurement supplied by the extension runtime.
pub trait TextMeasurer {
    /// Measures a text run at the given wrap width.
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2;

    /// Returns the row height egui uses for this font.
    fn row_height(&self, font: &UiFont) -> f32 {
        self.measure("M", font, f32::INFINITY).y
    }
}

/// One renderer-neutral drawing primitive in node-local coordinates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiShape {
    /// A filled and/or stroked rectangle.
    Rect {
        /// Local rectangle.
        rect: Rect,
        /// Optional fill color.
        fill: Option<UiColor>,
        /// Optional stroke color and width.
        stroke: Option<(UiColor, f32)>,
        /// Corner radius.
        corner: f32,
    },
    /// A polyline.
    Line {
        /// Local points.
        points: Vec<Pos2>,
        /// Stroke color.
        color: UiColor,
        /// Stroke width.
        width: f32,
    },
    /// A circle.
    Circle {
        /// Local center.
        center: Pos2,
        /// Radius.
        radius: f32,
        /// Optional fill color.
        fill: Option<UiColor>,
        /// Optional stroke color and width.
        stroke: Option<(UiColor, f32)>,
    },
    /// A filled and/or stroked polygon.
    Polygon {
        /// Local points.
        points: Vec<Pos2>,
        /// Optional fill color.
        fill: Option<UiColor>,
        /// Optional stroke color and width.
        stroke: Option<(UiColor, f32)>,
    },
    /// A host texture.
    Image {
        /// Local rectangle.
        rect: Rect,
        /// Host texture key.
        key: String,
        /// Tint color.
        tint: UiColor,
    },
}

/// A serializable visual tree node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiNode {
    pub kind: UiKind,
    pub size: SizePolicy,
}

/// Resolved appearance for one button state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ButtonAppearance {
    /// Inner padding around the label.
    pub padding: Vec2,
    /// Minimum allocated size.
    pub min_size: Vec2,
    /// Frame fill.
    pub fill: UiColor,
    /// Optional frame stroke.
    pub stroke: Option<(UiColor, f32)>,
    /// Uniform corner radius.
    pub corner: f32,
    /// Frame expansion outside the allocated rectangle.
    pub expansion: f32,
    /// Label color.
    pub text_color: UiColor,
}

impl Default for ButtonAppearance {
    fn default() -> Self {
        Self {
            padding: Vec2::new(4.0, 1.0),
            min_size: Vec2::new(0.0, 18.0),
            fill: UiColor::rgb(60, 60, 60),
            stroke: None,
            corner: 2.0,
            expansion: 0.0,
            text_color: UiColor::rgb(180, 180, 180),
        }
    }
}

/// Resolved appearance for one text-edit state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextEditAppearance {
    /// Field background.
    pub fill: UiColor,
    /// Frame stroke.
    pub stroke: Option<(UiColor, f32)>,
    /// Frame corner radius.
    pub corner: f32,
    /// Frame expansion outside the allocated rectangle.
    pub expansion: f32,
    /// Text color.
    pub text_color: UiColor,
    /// Hint text color.
    pub hint_color: UiColor,
}

impl Default for TextEditAppearance {
    fn default() -> Self {
        Self {
            fill: UiColor::rgb(30, 30, 30),
            stroke: Some((UiColor::rgb(60, 60, 60), 1.0)),
            corner: 2.0,
            expansion: 0.0,
            text_color: UiColor::rgb(180, 180, 180),
            hint_color: UiColor::rgb(140, 140, 140),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UiKind {
    Column {
        gap: f32,
        padding: Padding,
        children: Vec<UiNode>,
        /// Place children bottom-to-top.
        #[serde(default)]
        reverse: bool,
    },
    Row {
        gap: f32,
        padding: Padding,
        children: Vec<UiNode>,
        #[serde(default)]
        centered: bool,
        /// Place children right-to-left.
        #[serde(default)]
        reverse: bool,
        /// Wrap children onto new rows.
        #[serde(default)]
        wrap: bool,
    },
    Stack {
        padding: Padding,
        children: Vec<UiNode>,
    },
    Grid {
        columns: usize,
        spacing: Vec2,
        children: Vec<UiNode>,
    },
    Columns {
        columns: usize,
        gap: f32,
        padding: Padding,
        children: Vec<UiNode>,
    },
    Scroll {
        axis: Axis,
        child: Box<UiNode>,
        #[serde(default)]
        offset: Vec2,
        #[serde(default)]
        viewport: Option<Vec2>,
    },
    Spacer {
        size: Vec2,
    },
    Separator,
    Label {
        text: String,
        style: UiTextStyle,
        align: LabelAlign,
        #[serde(default)]
        truncate: bool,
    },
    TextEdit {
        text: String,
        style: UiTextStyle,
        #[serde(default)]
        appearance: TextEditAppearance,
        cursor: usize,
        anchor: Option<usize>,
        focused: bool,
        hovered: bool,
        multiline: bool,
        rows: usize,
        desired_width: f32,
        #[serde(default)]
        hint: Option<String>,
        #[serde(default)]
        password: bool,
    },
    Button {
        id: String,
        text: String,
        style: UiTextStyle,
        #[serde(default)]
        appearance: ButtonAppearance,
        #[serde(default)]
        truncate: bool,
        enabled: bool,
        #[serde(default)]
        hovered: bool,
        #[serde(default)]
        active: bool,
        #[serde(default)]
        selected: bool,
    },
    GuestEgui {
        key: String,
    },
    Shape {
        shape: UiShape,
    },
    Overlay {
        rect: Rect,
        #[serde(default)]
        layer: UiLayer,
        child: Box<UiNode>,
    },
}

/// Paints overlays in a stable back-to-front order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UiLayer {
    /// Menus, popups, and other transient panels.
    #[default]
    Overlay,
    /// Floating windows and drawers.
    Window,
    /// Tooltips are always painted above every other overlay.
    Tooltip,
}

impl UiNode {
    #[must_use]
    pub fn column(children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Column {
                gap: 8.0,
                padding: Padding::ZERO,
                children,
                reverse: false,
            },
            size: SizePolicy::auto().width(Length::Fill),
        }
    }

    #[must_use]
    pub fn row(children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Row {
                gap: 8.0,
                padding: Padding::ZERO,
                children,
                centered: false,
                reverse: false,
                wrap: false,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn stack(children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Stack {
                padding: Padding::ZERO,
                children,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn columns(columns: usize, gap: f32, children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Columns {
                columns: columns.max(1),
                gap,
                padding: Padding::ZERO,
                children,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn grid(columns: usize, spacing: Vec2, children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Grid {
                columns: columns.max(1),
                spacing,
                children,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn scroll(axis: Axis, child: Self) -> Self {
        Self::scroll_with(axis, Vec2::ZERO, None, child)
    }

    #[must_use]
    pub fn scroll_with(axis: Axis, offset: Vec2, viewport: Option<Vec2>, child: Self) -> Self {
        Self {
            kind: UiKind::Scroll {
                axis,
                child: Box::new(child),
                offset,
                viewport,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn spacer(size: Vec2) -> Self {
        Self {
            kind: UiKind::Spacer { size },
            size: SizePolicy::fixed(size),
        }
    }

    #[must_use]
    pub fn separator() -> Self {
        Self {
            kind: UiKind::Separator,
            size: SizePolicy::auto()
                .width(Length::Fill)
                .height(Length::Fixed(1.0)),
        }
    }

    #[must_use]
    pub fn label_aligned(text: impl Into<String>, style: UiTextStyle, align: LabelAlign) -> Self {
        Self {
            kind: UiKind::Label {
                text: text.into(),
                style,
                align,
                truncate: false,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn label(text: impl Into<String>) -> Self {
        Self::label_with_style(text, UiTextStyle::default())
    }

    #[must_use]
    pub fn label_with_style(text: impl Into<String>, style: UiTextStyle) -> Self {
        Self {
            kind: UiKind::Label {
                text: text.into(),
                style,
                align: LabelAlign::TopLeft,
                truncate: false,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn text_edit(
        text: impl Into<String>,
        style: UiTextStyle,
        cursor: usize,
        anchor: Option<usize>,
        focused: bool,
        multiline: bool,
        rows: usize,
        desired_width: f32,
    ) -> Self {
        Self::text_edit_with_options(
            text,
            style,
            cursor,
            anchor,
            focused,
            multiline,
            rows,
            desired_width,
            None,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn text_edit_with_options(
        text: impl Into<String>,
        style: UiTextStyle,
        cursor: usize,
        anchor: Option<usize>,
        focused: bool,
        multiline: bool,
        rows: usize,
        desired_width: f32,
        hint: Option<String>,
        password: bool,
    ) -> Self {
        Self {
            kind: UiKind::TextEdit {
                text: text.into(),
                style,
                appearance: TextEditAppearance::default(),
                cursor,
                anchor,
                focused,
                hovered: false,
                multiline,
                rows,
                desired_width,
                hint,
                password,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn with_text_edit_appearance(mut self, appearance: TextEditAppearance) -> Self {
        if let UiKind::TextEdit {
            appearance: current,
            ..
        } = &mut self.kind
        {
            *current = appearance;
        }
        self
    }

    #[must_use]
    pub fn button(text: impl Into<String>) -> Self {
        Self::button_with_id("", text)
    }

    #[must_use]
    pub fn button_with_id(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self::button_with_style(
            id,
            text,
            UiTextStyle::default(),
            ButtonAppearance::default(),
            true,
        )
    }

    #[must_use]
    pub fn button_with_style(
        id: impl Into<String>,
        text: impl Into<String>,
        style: UiTextStyle,
        appearance: ButtonAppearance,
        enabled: bool,
    ) -> Self {
        Self {
            kind: UiKind::Button {
                id: id.into(),
                text: text.into(),
                style,
                appearance,
                truncate: false,
                enabled,
                hovered: false,
                active: false,
                selected: false,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn truncated(mut self, truncate: bool) -> Self {
        match &mut self.kind {
            UiKind::Label {
                truncate: value, ..
            }
            | UiKind::Button {
                truncate: value, ..
            } => {
                *value = truncate;
            }
            _ => {}
        }
        self
    }

    #[must_use]
    pub fn guest_egui(key: impl Into<String>, size: Vec2) -> Self {
        Self {
            kind: UiKind::GuestEgui { key: key.into() },
            size: SizePolicy::fixed(size),
        }
    }

    #[must_use]
    pub fn shape(shape: UiShape, size: Vec2) -> Self {
        Self {
            kind: UiKind::Shape { shape },
            size: SizePolicy::fixed(size),
        }
    }

    #[must_use]
    pub fn overlay(rect: Rect, child: UiNode) -> Self {
        Self::overlay_with_layer(rect, child, UiLayer::Overlay)
    }

    #[must_use]
    pub fn overlay_with_layer(rect: Rect, child: UiNode, layer: UiLayer) -> Self {
        Self {
            kind: UiKind::Overlay {
                rect,
                layer,
                child: Box::new(child),
            },
            size: SizePolicy::fixed(Vec2::ZERO),
        }
    }

    #[must_use]
    pub fn with_size(mut self, size: SizePolicy) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn with_padding(self, padding: Padding) -> Self {
        match self.kind {
            UiKind::Column {
                gap,
                children,
                reverse,
                ..
            } => Self {
                kind: UiKind::Column {
                    gap,
                    padding,
                    children,
                    reverse,
                },
                size: self.size,
            },
            UiKind::Row {
                gap,
                children,
                centered,
                reverse,
                wrap,
                ..
            } => Self {
                kind: UiKind::Row {
                    gap,
                    padding,
                    children,
                    centered,
                    reverse,
                    wrap,
                },
                size: self.size,
            },
            UiKind::Stack { children, .. } => Self {
                kind: UiKind::Stack { padding, children },
                size: self.size,
            },
            UiKind::Columns {
                columns,
                gap,
                children,
                ..
            } => Self {
                kind: UiKind::Columns {
                    columns,
                    gap,
                    padding,
                    children,
                },
                size: self.size,
            },
            kind => Self {
                kind,
                size: self.size,
            },
        }
    }

    #[must_use]
    pub fn with_centered(mut self, centered: bool) -> Self {
        if let UiKind::Row {
            centered: current, ..
        } = &mut self.kind
        {
            *current = centered;
        }
        self
    }

    #[must_use]
    pub fn with_reverse(mut self, reverse: bool) -> Self {
        match &mut self.kind {
            UiKind::Column {
                reverse: current, ..
            }
            | UiKind::Row {
                reverse: current, ..
            } => {
                *current = reverse;
            }
            _ => {}
        }
        self
    }

    #[must_use]
    pub fn with_wrap(mut self, wrap: bool) -> Self {
        if let UiKind::Row { wrap: current, .. } = &mut self.kind {
            *current = wrap;
        }
        self
    }

    #[must_use]
    pub fn with_gap(mut self, gap: f32) -> Self {
        match &mut self.kind {
            UiKind::Column { gap: current, .. } | UiKind::Row { gap: current, .. } => {
                *current = gap;
            }
            _ => {}
        }
        self
    }

    /// Measures this node against the available size.
    #[must_use]
    pub fn measure_with(&self, measurer: &dyn TextMeasurer, available: Vec2) -> Vec2 {
        self.measure(measurer, available)
    }

    fn measure(&self, measurer: &dyn TextMeasurer, available: Vec2) -> Vec2 {
        let content = match &self.kind {
            UiKind::Column {
                gap,
                padding,
                children,
                ..
            } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let mut max_width: f32 = 0.0;
                let mut total_height = 0.0;
                for (index, child) in children.iter().enumerate() {
                    let child_size = child.measure(measurer, vec2(inner.x, f32::INFINITY));
                    max_width = max_width.max(child_size.x);
                    total_height += child_size.y;
                    if index + 1 < children.len() {
                        total_height += *gap;
                    }
                }
                let width = if inner.x.is_finite() {
                    inner.x
                } else {
                    max_width
                };
                vec2(width, total_height) + padding.size()
            }
            UiKind::Row {
                gap,
                padding,
                children,
                wrap,
                ..
            } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                if *wrap {
                    let mut ui = LayoutUi::new(
                        Rect::from_min_size(Pos2::ZERO, inner),
                        Layout::left_to_right(Align::TOP).with_main_wrap(true),
                        Spacing::new(vec2(*gap, 0.0)),
                    );
                    for child in children {
                        let child_size = child.measure(measurer, inner);
                        ui.allocate_space(child_size);
                    }
                    ui.min_rect().size() + padding.size()
                } else {
                    let mut total_width = 0.0;
                    let mut max_height: f32 = 0.0;
                    for (index, child) in children.iter().enumerate() {
                        let child_size = child.measure(measurer, inner);
                        total_width += child_size.x;
                        max_height = max_height.max(child_size.y);
                        if index + 1 < children.len() {
                            total_width += *gap;
                        }
                    }
                    vec2(total_width, max_height) + padding.size()
                }
            }
            UiKind::Stack { padding, children } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let mut size = Vec2::ZERO;
                for child in children {
                    size = size.max(child.measure(measurer, inner));
                }
                size + padding.size()
            }
            UiKind::Scroll {
                axis,
                child,
                viewport,
                ..
            } => {
                let extent = viewport.unwrap_or(available);
                let content_available = match axis {
                    Axis::Vertical => vec2(available.x, f32::INFINITY),
                    Axis::Horizontal => vec2(f32::INFINITY, available.y),
                };
                let content = child.measure(measurer, content_available);
                match axis {
                    Axis::Vertical => vec2(content.x, content.y.min(extent.y)),
                    Axis::Horizontal => vec2(content.x.min(extent.x), content.y),
                }
            }
            UiKind::Grid {
                columns,
                spacing,
                children,
            } => {
                let (widths, heights) = grid_cells(measurer, children, *columns, available);
                let width = widths.iter().sum::<f32>()
                    + spacing.x * (widths.len().saturating_sub(1)) as f32;
                let height = heights.iter().sum::<f32>()
                    + spacing.y * (heights.len().saturating_sub(1)) as f32;
                vec2(width, height)
            }
            UiKind::Columns {
                columns,
                gap,
                padding,
                children,
            } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let count = (*columns).max(1);
                let width: f32 =
                    ((inner.x - *gap * count.saturating_sub(1) as f32) / count as f32).max(0.0);
                let mut height: f32 = 0.0;
                for child in children {
                    height = height.max(child.measure(measurer, vec2(width, inner.y)).y);
                }
                vec2(inner.x, height) + padding.size()
            }
            UiKind::Spacer { size } => *size,
            UiKind::Separator => vec2(available.x, 1.0),
            UiKind::Label {
                text,
                style,
                truncate,
                ..
            } => {
                let wrap = if available.x.is_finite() {
                    available.x
                } else {
                    f32::INFINITY
                };
                if *truncate {
                    let shown = truncate_text(measurer, text, &style.font, wrap);
                    measurer.measure(&shown, &style.font, f32::INFINITY)
                } else {
                    measurer.measure(text, &style.font, wrap)
                }
            }
            UiKind::TextEdit {
                text,
                style,
                multiline,
                rows,
                desired_width,
                ..
            } => {
                let wrap = if *multiline {
                    desired_width.max(1.0)
                } else {
                    f32::INFINITY
                };
                let galley = measurer.measure(text, &style.font, wrap);
                let width = desired_width + 8.0;
                let line_height = measurer.row_height(&style.font);
                let height = galley.y.max(*rows as f32 * line_height) + 4.0;
                vec2(width, height)
            }
            UiKind::Button {
                text,
                style,
                appearance,
                truncate,
                ..
            } => {
                if *truncate {
                    let width = available.x - appearance.padding.x * 2.0;
                    let shown = truncate_text(measurer, text, &style.font, width.max(0.0));
                    let galley = measurer.measure(&shown, &style.font, f32::INFINITY);
                    (galley + appearance.padding * 2.0).max(appearance.min_size)
                } else {
                    let galley = measurer.measure(text, &style.font, f32::INFINITY);
                    (galley + appearance.padding * 2.0).max(appearance.min_size)
                }
            }
            UiKind::GuestEgui { .. } | UiKind::Shape { .. } | UiKind::Overlay { .. } => Vec2::ZERO,
        };
        self.size.resolve(content, available)
    }

    /// Places this node into `rect`.
    #[must_use]
    pub fn place_with(
        &self,
        measurer: &dyn TextMeasurer,
        rect: Rect,
        clip_rect: Rect,
    ) -> PlacedNode {
        self.place(measurer, rect, clip_rect)
    }

    fn place(&self, measurer: &dyn TextMeasurer, rect: Rect, clip_rect: Rect) -> PlacedNode {
        match &self.kind {
            UiKind::Column {
                gap,
                padding,
                children,
                reverse,
            } => {
                let inner = inner_rect(rect, *padding);
                let layout = if *reverse {
                    Layout::bottom_up(Align::LEFT)
                } else {
                    Layout::top_down(Align::LEFT)
                };
                let mut ui = LayoutUi::new(inner, layout, Spacing::new(vec2(0.0, *gap)));
                let placed = children
                    .iter()
                    .map(|child| {
                        let size = child.measure(measurer, inner.size());
                        let child_rect = ui.allocate_space(size);
                        child.place(measurer, child_rect, clip_rect)
                    })
                    .collect();
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Row {
                gap,
                padding,
                children,
                centered,
                reverse,
                wrap,
            } => {
                let inner = inner_rect(rect, *padding);
                let layout = if *reverse {
                    Layout::right_to_left(Align::TOP)
                } else {
                    Layout::left_to_right(Align::TOP)
                }
                .with_main_wrap(*wrap);
                let mut ui = LayoutUi::new(inner, layout, Spacing::new(vec2(*gap, 0.0)));
                let placed = children
                    .iter()
                    .map(|child| {
                        let size = child.measure(measurer, inner.size());
                        let mut child_rect = ui.allocate_space(size);
                        if *centered && !*wrap {
                            child_rect =
                                child_rect.translate(vec2(0.0, (inner.height() - size.y) * 0.5));
                        }
                        child.place(measurer, child_rect, clip_rect)
                    })
                    .collect();
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Stack { padding, children } => {
                let inner = inner_rect(rect, *padding);
                let placed = children
                    .iter()
                    .map(|child| {
                        let size = child.measure(measurer, inner.size());
                        let child_rect = Rect::from_min_size(inner.min, size);
                        child.place(measurer, child_rect, clip_rect)
                    })
                    .collect();
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Scroll {
                axis,
                child,
                offset,
                ..
            } => {
                let content_available = match axis {
                    Axis::Vertical => vec2(rect.width(), f32::INFINITY),
                    Axis::Horizontal => vec2(f32::INFINITY, rect.height()),
                };
                let content_size = child.measure(measurer, content_available);
                let content_rect = Rect::from_min_size(rect.min - *offset, content_size);
                let child = child.place(measurer, content_rect, rect);
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Scroll {
                        content_size,
                        offset: *offset,
                    },
                    children: vec![child],
                }
            }
            UiKind::Grid {
                columns,
                spacing,
                children,
            } => {
                let (widths, heights) = grid_cells(measurer, children, *columns, rect.size());
                let mut placed = Vec::with_capacity(children.len());
                let mut y = rect.top();
                let mut index = 0;
                for height in &heights {
                    let mut x = rect.left();
                    for width in &widths {
                        if index >= children.len() {
                            break;
                        }
                        let child = &children[index];
                        index += 1;
                        let size = child.measure(measurer, vec2(width.max(0.0), height.max(0.0)));
                        let cell = Rect::from_min_size(Pos2::new(x, y), vec2(*width, *height));
                        let child_rect = Rect::from_min_size(
                            Pos2::new(cell.left(), cell.center().y - size.y * 0.5),
                            size,
                        );
                        placed.push(child.place(measurer, child_rect, clip_rect));
                        x += width + spacing.x;
                    }
                    y += height + spacing.y;
                }
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Columns {
                columns,
                gap,
                padding,
                children,
            } => {
                let inner = inner_rect(rect, *padding);
                let count = (*columns).max(1);
                let width: f32 = ((inner.width() - *gap * count.saturating_sub(1) as f32)
                    / count as f32)
                    .max(0.0);
                let placed = children
                    .iter()
                    .enumerate()
                    .map(|(index, child)| {
                        let size = child.measure(measurer, vec2(width, inner.height()));
                        let x = inner.left() + index as f32 * (width + *gap);
                        let child_rect =
                            Rect::from_min_size(Pos2::new(x, inner.top()), vec2(width, size.y));
                        child.place(measurer, child_rect, clip_rect)
                    })
                    .collect();
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Spacer { .. } => PlacedNode {
                rect,
                clip_rect,
                kind: PlacedKind::Spacer,
                children: Vec::new(),
            },
            UiKind::Separator => PlacedNode {
                rect,
                clip_rect,
                kind: PlacedKind::Separator,
                children: Vec::new(),
            },
            UiKind::Label {
                text,
                style,
                align,
                truncate,
            } => {
                let (shown, wrap) = if *truncate {
                    (
                        truncate_text(measurer, text, &style.font, rect.width()),
                        f32::INFINITY,
                    )
                } else {
                    let wrap = if rect.width().is_finite() {
                        rect.width()
                    } else {
                        f32::INFINITY
                    };
                    (text.clone(), wrap)
                };
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Label {
                        text: shown,
                        style: style.clone(),
                        align: *align,
                        truncate: *truncate,
                        wrap_width: wrap,
                    },
                    children: Vec::new(),
                }
            }
            UiKind::TextEdit {
                text,
                style,
                appearance,
                cursor,
                anchor,
                focused,
                hovered,
                multiline,
                rows,
                desired_width,
                hint,
                password,
            } => PlacedNode {
                kind: PlacedKind::TextEdit {
                    text: text.clone(),
                    style: style.clone(),
                    appearance: *appearance,
                    cursor: *cursor,
                    anchor: *anchor,
                    focused: *focused,
                    hovered: *hovered,
                    multiline: *multiline,
                    rows: *rows,
                    hint: hint.clone(),
                    password: *password,
                    wrap_width: if *multiline {
                        desired_width.max(1.0)
                    } else {
                        f32::INFINITY
                    },
                },
                rect,
                clip_rect,
                children: Vec::new(),
            },
            UiKind::Button {
                id,
                text,
                style,
                appearance,
                truncate,
                enabled,
                hovered,
                active,
                selected,
            } => {
                let (shown, wrap) = if *truncate {
                    let width = rect.width() - appearance.padding.x * 2.0;
                    (
                        truncate_text(measurer, text, &style.font, width.max(0.0)),
                        f32::INFINITY,
                    )
                } else {
                    let wrap = if rect.width().is_finite() {
                        rect.width()
                    } else {
                        f32::INFINITY
                    };
                    (text.clone(), wrap)
                };
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Button {
                        id: id.clone(),
                        text: shown,
                        style: style.clone(),
                        appearance: *appearance,
                        truncate: *truncate,
                        wrap_width: wrap,
                        enabled: *enabled,
                        hovered: *hovered,
                        active: *active,
                        selected: *selected,
                    },
                    children: Vec::new(),
                }
            }
            UiKind::GuestEgui { key } => PlacedNode {
                rect,
                clip_rect,
                kind: PlacedKind::GuestEgui { key: key.clone() },
                children: Vec::new(),
            },
            UiKind::Shape { shape } => PlacedNode {
                rect,
                clip_rect,
                kind: PlacedKind::Shape {
                    shape: shape.clone(),
                },
                children: Vec::new(),
            },
            UiKind::Overlay { rect, child, .. } => {
                let child = child.place(measurer, *rect, clip_rect);
                PlacedNode {
                    rect: *rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: vec![child],
                }
            }
        }
    }
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn truncate_text(measurer: &dyn TextMeasurer, text: &str, font: &UiFont, max_width: f32) -> String {
    if !max_width.is_finite() || measurer.measure(text, font, f32::INFINITY).x <= max_width {
        return text.to_owned();
    }
    let ellipsis = "…";
    if measurer.measure(ellipsis, font, f32::INFINITY).x > max_width {
        return String::new();
    }
    let mut low = 0;
    let mut high = text.len();
    let mut best = 0;
    while low <= high {
        let mid = floor_char_boundary(text, (low + high) / 2);
        let candidate = format!("{}{}", &text[..mid], ellipsis);
        if measurer.measure(&candidate, font, f32::INFINITY).x <= max_width {
            best = mid;
            low = mid + 1;
        } else {
            high = mid.saturating_sub(1);
        }
    }
    format!("{}{}", &text[..best], ellipsis)
}

fn grid_cells(
    measurer: &dyn TextMeasurer,
    children: &[UiNode],
    columns: usize,
    available: Vec2,
) -> (Vec<f32>, Vec<f32>) {
    let columns = columns.max(1);
    let rows = children.len().div_ceil(columns);
    let mut widths = vec![40.0f32; columns];
    let mut heights = vec![24.0f32; rows];
    for (index, child) in children.iter().enumerate() {
        let size = child.measure(measurer, available);
        let column = index % columns;
        let row = index / columns;
        widths[column] = widths[column].max(size.x);
        heights[row] = heights[row].max(size.y);
    }
    (widths, heights)
}

fn inner_rect(rect: Rect, padding: Padding) -> Rect {
    let size = (rect.size() - padding.size()).max(Vec2::ZERO);
    Rect::from_min_size(rect.min + vec2(padding.left, padding.top), size)
}

/// One laid-out node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlacedNode {
    pub rect: Rect,
    pub clip_rect: Rect,
    pub kind: PlacedKind,
    pub children: Vec<PlacedNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PlacedKind {
    Container,
    Scroll {
        content_size: Vec2,
        offset: Vec2,
    },
    Spacer,
    Separator,
    Label {
        text: String,
        style: UiTextStyle,
        align: LabelAlign,
        truncate: bool,
        wrap_width: f32,
    },
    TextEdit {
        text: String,
        style: UiTextStyle,
        appearance: TextEditAppearance,
        cursor: usize,
        anchor: Option<usize>,
        focused: bool,
        hovered: bool,
        multiline: bool,
        rows: usize,
        hint: Option<String>,
        password: bool,
        wrap_width: f32,
    },
    Button {
        id: String,
        text: String,
        style: UiTextStyle,
        appearance: ButtonAppearance,
        truncate: bool,
        wrap_width: f32,
        enabled: bool,
        hovered: bool,
        active: bool,
        selected: bool,
    },
    GuestEgui {
        key: String,
    },
    Shape {
        shape: UiShape,
    },
}

/// A resolved layout tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub size: Vec2,
    pub root: PlacedNode,
}

impl Scene {
    #[must_use]
    pub fn layout(root: &UiNode, available: Vec2, measurer: &dyn TextMeasurer) -> Self {
        let size = root.measure(measurer, available);
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        Self {
            size,
            root: root.place(measurer, rect, rect),
        }
    }

    /// Visits every guest-egui leaf with its viewport rect.
    pub fn guest_leaves(&self) -> impl Iterator<Item = (&str, Rect)> {
        fn collect<'a>(node: &'a PlacedNode, out: &mut Vec<(&'a str, Rect)>) {
            if let PlacedKind::GuestEgui { key } = &node.kind {
                out.push((key.as_str(), node.rect));
            }
            for child in &node.children {
                collect(child, out);
            }
        }

        let mut leaves = Vec::new();
        collect(&self.root, &mut leaves);
        leaves.into_iter()
    }
}
