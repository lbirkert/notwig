//! Guest-owned immediate-mode UI builder.

use std::sync::{Arc, Mutex, OnceLock};

use egui::emath::{Align, Rect, Vec2};
use egui::{Color32, FontFamily, FontId};
use notwig_ui_layout::{
    Layout, LayoutUi, Padding, PlacedNode, Scene, SizePolicy, Spacing, TextMeasurer, UiFont,
    UiFontFamily, UiNode, UiTextStyle,
};
use serde::{Deserialize, Serialize};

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
}

impl GuestLayoutEngine {
    fn new() -> Self {
        let context = egui::Context::default();
        let _ = context.run(egui::RawInput::default(), |_| {});
        Self { context }
    }
}

impl TextMeasurer for GuestLayoutEngine {
    fn measure(&self, text: &str, font: &UiFont, wrap_width: f32) -> Vec2 {
        let family = match &font.family {
            UiFontFamily::Proportional => FontFamily::Proportional,
            UiFontFamily::Monospace => FontFamily::Monospace,
            UiFontFamily::Name(name) => FontFamily::Name(Arc::from(name.as_str())),
        };
        let font_id = FontId::new(font.size, family);
        self.context
            .fonts(|fonts| fonts.layout(text.to_owned(), font_id, Color32::WHITE, wrap_width))
            .size()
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
}

impl UiBuilder {
    /// Creates a root builder using the default vertical layout.
    #[must_use]
    pub fn new(max_rect: Rect) -> Self {
        Self::with_layout(max_rect, Layout::top_down(Align::LEFT), Spacing::default())
    }

    /// Creates a builder with an explicit layout and spacing.
    #[must_use]
    pub fn with_layout(max_rect: Rect, layout: Layout, spacing: Spacing) -> Self {
        Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, layout, spacing),
            clip_rect: max_rect,
            id: 0,
        }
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
        }
    }

    /// Merges a child builder into this builder and advances the parent cursor.
    pub fn add(&mut self, child: Self) {
        let size = child.size();
        let node = child.finish();
        self.add_node(node, size);
    }

    /// Adds a column container.
    pub fn column(&mut self, gap: f32, padding: Padding, add_contents: impl FnOnce(&mut Self)) {
        let max_rect = self.layout.available_rect_before_wrap();
        let mut child = Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(
                max_rect,
                Layout::top_down(Align::LEFT),
                Spacing::new(Vec2::new(0.0, gap)),
            ),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
        };
        add_contents(&mut child);
        let size = child.size() + padding.size();
        let node = UiNode::column(child.nodes)
            .with_gap(gap)
            .with_padding(padding)
            .with_size(SizePolicy::fixed(size));
        self.add_node(node, size);
    }

    /// Adds a row container.
    pub fn row(&mut self, gap: f32, padding: Padding, add_contents: impl FnOnce(&mut Self)) {
        let max_rect = self.layout.available_rect_before_wrap();
        let mut child = Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(
                max_rect,
                Layout::left_to_right(Align::TOP),
                Spacing::new(Vec2::new(gap, 0.0)),
            ),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
        };
        add_contents(&mut child);
        let size = child.size() + padding.size();
        let node = UiNode::row(child.nodes)
            .with_gap(gap)
            .with_padding(padding)
            .with_size(SizePolicy::fixed(size));
        self.add_node(node, size);
    }

    /// Adds a stack container.
    pub fn stack(&mut self, padding: Padding, add_contents: impl FnOnce(&mut Self)) {
        let max_rect = self.layout.available_rect_before_wrap();
        let mut child = Self {
            nodes: Vec::new(),
            layout: LayoutUi::new(max_rect, Layout::top_down(Align::LEFT), Spacing::default()),
            clip_rect: self.clip_rect.intersect(max_rect),
            id: self.id.wrapping_add(1),
        };
        add_contents(&mut child);
        let size = child.size() + padding.size();
        let node = UiNode::stack(child.nodes)
            .with_padding(padding)
            .with_size(SizePolicy::fixed(size));
        self.add_node(node, size);
    }

    /// Returns the current layout rectangle for this builder.
    #[must_use]
    pub fn min_rect(&self) -> Rect {
        self.layout.min_rect()
    }

    /// Returns the size of this builder.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        self.min_rect().size()
    }

    /// Adds a label with the default text style.
    pub fn label(&mut self, text: impl Into<String>) {
        self.label_with_style(text, UiTextStyle::default());
    }

    /// Adds a label with an explicit text style.
    pub fn label_with_style(&mut self, text: impl Into<String>, style: UiTextStyle) {
        self.push(UiNode::label_with_style(text, style));
    }

    /// Adds a button with the default text style.
    pub fn button(&mut self, id: impl Into<String>, text: impl Into<String>) {
        self.button_with_style(id, text, UiTextStyle::default(), true);
    }

    /// Adds a button with an explicit text style.
    pub fn button_with_style(
        &mut self,
        id: impl Into<String>,
        text: impl Into<String>,
        style: UiTextStyle,
        enabled: bool,
    ) {
        self.push(UiNode::button_with_style(id, text, style, enabled));
    }

    /// Adds a separator spanning the current available width.
    pub fn separator(&mut self) {
        self.push(UiNode::separator());
    }

    /// Adds fixed empty space.
    pub fn spacer(&mut self, size: Vec2) {
        self.push(UiNode::spacer(size));
    }

    /// Adds a guest-egui leaf with a stable key and fixed size.
    pub fn guest_egui(&mut self, key: impl Into<String>, size: Vec2) {
        self.push(UiNode::guest_egui(key, size));
    }

    /// Finishes the builder as a renderer node.
    #[must_use]
    pub fn finish(self) -> UiNode {
        let size = self.size();
        let mut nodes = self.nodes;
        let node = match nodes.len() {
            0 => UiNode::spacer(Vec2::ZERO),
            1 => nodes.remove(0),
            _ => UiNode::column(nodes),
        };
        node.with_size(SizePolicy::fixed(size))
    }

    /// Lays out this builder into a placed scene.
    #[must_use]
    pub fn scene(self, available: Vec2) -> Scene {
        let node = self.finish();
        with_engine(|engine| Scene::layout(&node, available, engine))
    }

    fn push(&mut self, node: UiNode) {
        let available = self.layout.available_size_before_wrap();
        let size = with_engine(|engine| node.measure_with(engine, available));
        self.add_node(node, size);
    }

    fn add_node(&mut self, node: UiNode, size: Vec2) {
        let rect = Rect::from_min_size(self.layout.next_widget_position(), size);
        self.layout.advance_cursor_after_rect(rect);
        self.nodes.push(node.with_size(SizePolicy::fixed(size)));
    }
}

impl UiBuilder {
    /// Returns the placed root for tests and host adapters.
    #[must_use]
    pub fn placed(self, available: Vec2) -> PlacedNode {
        self.scene(available).root
    }
}
