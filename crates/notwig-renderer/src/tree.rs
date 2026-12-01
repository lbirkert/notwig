use std::sync::Arc;

use egui::{Color32, FontId, Galley};
use emath::{Align, Pos2, Rect, Vec2, vec2};

use crate::layout::Layout;
use crate::{LayoutUi, Spacing, Theme};

/// Layout axis for scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// Box padding in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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

/// A host-side visual tree node.
#[derive(Clone, Debug, PartialEq)]
pub struct UiNode {
    pub kind: UiKind,
    pub size: SizePolicy,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiKind {
    Column {
        gap: f32,
        padding: Padding,
        children: Vec<UiNode>,
    },
    Row {
        gap: f32,
        padding: Padding,
        children: Vec<UiNode>,
    },
    Stack {
        padding: Padding,
        children: Vec<UiNode>,
    },
    Scroll {
        axis: Axis,
        child: Box<UiNode>,
    },
    Spacer {
        size: Vec2,
    },
    Separator,
    Label {
        text: String,
        font: FontId,
        color: Option<Color32>,
    },
    Button {
        id: String,
        label: String,
        enabled: bool,
    },
    GuestEgui {
        key: String,
    },
}

impl UiNode {
    #[must_use]
    pub fn column(children: Vec<Self>) -> Self {
        Self {
            kind: UiKind::Column {
                gap: 8.0,
                padding: Padding::ZERO,
                children,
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
    pub fn scroll(axis: Axis, child: Self) -> Self {
        Self {
            kind: UiKind::Scroll {
                axis,
                child: Box::new(child),
            },
            size: SizePolicy::fill(),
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
    pub fn label(text: impl Into<String>) -> Self {
        Self {
            kind: UiKind::Label {
                text: text.into(),
                font: FontId::proportional(14.0),
                color: None,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn button(label: impl Into<String>) -> Self {
        Self::button_with_id("", label)
    }

    #[must_use]
    pub fn button_with_id(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: UiKind::Button {
                id: id.into(),
                label: label.into(),
                enabled: true,
            },
            size: SizePolicy::auto(),
        }
    }

    #[must_use]
    pub fn guest_egui(key: impl Into<String>, size: Vec2) -> Self {
        Self {
            kind: UiKind::GuestEgui { key: key.into() },
            size: SizePolicy::fixed(size),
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
            UiKind::Column { gap, children, .. } => Self {
                kind: UiKind::Column {
                    gap,
                    padding,
                    children,
                },
                size: self.size,
            },
            UiKind::Row { gap, children, .. } => Self {
                kind: UiKind::Row {
                    gap,
                    padding,
                    children,
                },
                size: self.size,
            },
            UiKind::Stack { children, .. } => Self {
                kind: UiKind::Stack { padding, children },
                size: self.size,
            },
            kind => Self {
                kind,
                size: self.size,
            },
        }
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

    fn measure(&self, theme: &Theme, available: Vec2, ctx: &egui::Context) -> Vec2 {
        let content = match &self.kind {
            UiKind::Column {
                gap,
                padding,
                children,
            } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let mut max_width: f32 = 0.0;
                let mut total_height = 0.0;
                for (index, child) in children.iter().enumerate() {
                    let measured = child.measure(theme, vec2(inner.x, f32::INFINITY), ctx);
                    max_width = max_width.max(measured.x);
                    total_height += measured.y;
                    if index + 1 < children.len() {
                        total_height += *gap;
                    }
                }
                vec2(max_width, total_height) + padding.size()
            }
            UiKind::Row {
                gap,
                padding,
                children,
            } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let mut total_width = 0.0;
                let mut max_height: f32 = 0.0;
                for (index, child) in children.iter().enumerate() {
                    let measured = child.measure(theme, inner, ctx);
                    total_width += measured.x;
                    max_height = max_height.max(measured.y);
                    if index + 1 < children.len() {
                        total_width += *gap;
                    }
                }
                vec2(total_width, max_height) + padding.size()
            }
            UiKind::Stack { padding, children } => {
                let inner = (available - padding.size()).max(Vec2::ZERO);
                let mut size = Vec2::ZERO;
                for child in children {
                    size = size.max(child.measure(theme, inner, ctx));
                }
                size + padding.size()
            }
            UiKind::Scroll { axis, child } => {
                let content_available = match axis {
                    Axis::Vertical => vec2(available.x, f32::INFINITY),
                    Axis::Horizontal => vec2(f32::INFINITY, available.y),
                };
                let content = child.measure(theme, content_available, ctx);
                match axis {
                    Axis::Vertical => vec2(content.x, content.y.min(available.y)),
                    Axis::Horizontal => vec2(content.x.min(available.x), content.y),
                }
            }
            UiKind::Spacer { size } => *size,
            UiKind::Separator => vec2(available.x, 1.0),
            UiKind::Label { text, font, .. } => {
                let wrap = if available.x.is_finite() {
                    available.x
                } else {
                    f32::INFINITY
                };
                let galley = text_galley(ctx, text, font, theme.text, wrap);
                galley.size()
            }
            UiKind::Button { label, .. } => {
                let galley = text_galley(
                    ctx,
                    label,
                    &FontId::proportional(14.0),
                    theme.text,
                    f32::INFINITY,
                );
                (galley.size() + vec2(16.0, 8.0)).max(vec2(44.0, 20.0))
            }
            UiKind::GuestEgui { .. } => Vec2::ZERO,
        };
        self.size.resolve(content, available)
    }

    fn place(&self, theme: &Theme, ctx: &egui::Context, rect: Rect, clip_rect: Rect) -> PlacedNode {
        match &self.kind {
            UiKind::Column {
                gap,
                padding,
                children,
            } => {
                let inner = inner_rect(rect, *padding);
                let mut ui = LayoutUi::new(
                    inner,
                    Layout::top_down(Align::LEFT),
                    Spacing::new(vec2(0.0, *gap)),
                );
                let placed = children
                    .iter()
                    .map(|child| {
                        let size = child.measure(theme, inner.size(), ctx);
                        let child_rect = ui.allocate_space(size);
                        child.place(theme, ctx, child_rect, clip_rect)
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
            } => {
                let inner = inner_rect(rect, *padding);
                let mut ui = LayoutUi::new(
                    inner,
                    Layout::left_to_right(Align::TOP),
                    Spacing::new(vec2(*gap, 0.0)),
                );
                let placed = children
                    .iter()
                    .map(|child| {
                        let size = child.measure(theme, inner.size(), ctx);
                        let child_rect = ui.allocate_space(size);
                        child.place(theme, ctx, child_rect, clip_rect)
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
                        let size = child.measure(theme, inner.size(), ctx);
                        let child_rect = Rect::from_min_size(inner.min, size);
                        child.place(theme, ctx, child_rect, clip_rect)
                    })
                    .collect();
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Container,
                    children: placed,
                }
            }
            UiKind::Scroll { axis, child } => {
                let content_available = match axis {
                    Axis::Vertical => vec2(rect.width(), f32::INFINITY),
                    Axis::Horizontal => vec2(f32::INFINITY, rect.height()),
                };
                let content_size = child.measure(theme, content_available, ctx);
                let content_rect = Rect::from_min_size(rect.min, content_size);
                let child = child.place(theme, ctx, content_rect, rect);
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Scroll {
                        content_size,
                        offset: Vec2::ZERO,
                    },
                    children: vec![child],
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
            UiKind::Label { text, font, color } => {
                let wrap = if rect.width().is_finite() {
                    rect.width()
                } else {
                    f32::INFINITY
                };
                let color = color.unwrap_or(theme.text);
                let galley = text_galley(ctx, text, font, color, wrap);
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Label { galley, color },
                    children: Vec::new(),
                }
            }
            UiKind::Button { id, label, enabled } => {
                let color = if *enabled {
                    theme.text
                } else {
                    theme.text_muted
                };
                let galley = text_galley(
                    ctx,
                    label,
                    &FontId::proportional(14.0),
                    color,
                    f32::INFINITY,
                );
                PlacedNode {
                    rect,
                    clip_rect,
                    kind: PlacedKind::Button {
                        id: id.clone(),
                        galley,
                        color,
                        enabled: *enabled,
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
        }
    }
}

fn inner_rect(rect: Rect, padding: Padding) -> Rect {
    let size = (rect.size() - padding.size()).max(Vec2::ZERO);
    Rect::from_min_size(rect.min + vec2(padding.left, padding.top), size)
}

fn text_galley(
    ctx: &egui::Context,
    text: &str,
    font: &FontId,
    color: Color32,
    wrap_width: f32,
) -> Arc<Galley> {
    ctx.fonts(|fonts| fonts.layout(text.to_owned(), font.clone(), color, wrap_width))
}

/// One laid-out node.
#[derive(Clone, Debug)]
pub struct PlacedNode {
    pub rect: Rect,
    pub clip_rect: Rect,
    pub kind: PlacedKind,
    pub children: Vec<PlacedNode>,
}

#[derive(Clone, Debug)]
pub enum PlacedKind {
    Container,
    Scroll {
        content_size: Vec2,
        offset: Vec2,
    },
    Spacer,
    Separator,
    Label {
        galley: Arc<Galley>,
        color: Color32,
    },
    Button {
        id: String,
        galley: Arc<Galley>,
        color: Color32,
        enabled: bool,
    },
    GuestEgui {
        key: String,
    },
}

/// A resolved layout tree.
#[derive(Clone, Debug)]
pub struct Scene {
    pub size: Vec2,
    pub root: PlacedNode,
}

impl Scene {
    #[must_use]
    pub fn layout(root: &UiNode, theme: &Theme, available: Vec2, ctx: &egui::Context) -> Self {
        let size = root.measure(theme, available, ctx);
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        Self {
            size,
            root: root.place(theme, ctx, rect, rect),
        }
    }

    pub fn paint(&self, painter: &egui::Painter, theme: &Theme) {
        paint_node(painter, &self.root, theme);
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

fn paint_node(painter: &egui::Painter, node: &PlacedNode, theme: &Theme) {
    let painter = painter.with_clip_rect(node.clip_rect);
    match &node.kind {
        PlacedKind::Container
        | PlacedKind::Scroll { .. }
        | PlacedKind::Spacer
        | PlacedKind::GuestEgui { .. } => {
            // Guest egui leaves are composited by the host; containers have no
            // background of their own.
        }
        PlacedKind::Separator => {
            painter.line_segment(
                [node.rect.left_center(), node.rect.right_center()],
                (1.0, theme.border),
            );
        }
        PlacedKind::Label { galley, color } => {
            painter.galley(node.rect.min, galley.clone(), *color);
        }
        PlacedKind::Button {
            id: _,
            galley,
            color,
            enabled,
        } => {
            let fill = if *enabled {
                theme.button
            } else {
                theme.button_disabled
            };
            painter.rect_filled(node.rect, egui::CornerRadius::same(3), fill);
            painter.rect_stroke(
                node.rect,
                egui::CornerRadius::same(3),
                (1.0, theme.border),
                egui::StrokeKind::Inside,
            );
            let pos = node.rect.center() - galley.size() / 2.0;
            painter.galley(pos, galley.clone(), *color);
        }
    }
    for child in &node.children {
        paint_node(&painter, child, theme);
    }
}
