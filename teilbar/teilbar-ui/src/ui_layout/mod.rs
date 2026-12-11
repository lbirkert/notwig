//! No-paint, egui-compatible UI layout core.

#![allow(
    clippy::manual_midpoint,
    clippy::trivially_copy_pass_by_ref,
    clippy::unnecessary_semicolon
)]

mod layout;
mod placer;
mod tree;

pub use layout::{Direction, Layout, Region};
pub use placer::Placer;
pub use tree::{
    Axis, ButtonAppearance, LabelAlign, Length, Padding, PlacedKind, PlacedNode, Scene, SizePolicy,
    TextEditAppearance, TextMeasurer, UiColor, UiFont, UiFontFamily, UiKind, UiLayer, UiNode,
    UiShape, UiTextStyle,
};

use emath::{Pos2, Rect, Vec2, vec2};
use serde::{Deserialize, Serialize};

/// Spacing used while advancing the layout cursor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spacing {
    pub item_spacing: Vec2,
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            item_spacing: vec2(8.0, 3.0),
        }
    }
}

impl Spacing {
    #[must_use]
    pub const fn new(item_spacing: Vec2) -> Self {
        Self { item_spacing }
    }
}

/// A measured, egui-compatible layout cursor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayoutUi {
    placer: Placer,
    spacing: Spacing,
}

impl LayoutUi {
    #[must_use]
    pub fn new(max_rect: Rect, layout: Layout, spacing: Spacing) -> Self {
        Self {
            placer: Placer::new(max_rect, layout),
            spacing,
        }
    }
    pub fn layout(&self) -> &Layout {
        self.placer.layout()
    }
    pub fn spacing(&self) -> Spacing {
        self.spacing
    }
    pub fn spacing_mut(&mut self) -> &mut Spacing {
        &mut self.spacing
    }
    pub fn set_spacing(&mut self, spacing: Spacing) {
        self.spacing = spacing;
    }
    pub fn min_rect(&self) -> Rect {
        self.placer.min_rect()
    }
    pub fn max_rect(&self) -> Rect {
        self.placer.max_rect()
    }
    pub fn cursor(&self) -> Rect {
        self.placer.cursor()
    }
    pub fn next_widget_position(&self) -> Pos2 {
        self.placer.next_widget_position()
    }
    pub fn available_size(&self) -> Vec2 {
        self.placer.available_size()
    }
    pub fn available_rect_before_wrap(&self) -> Rect {
        self.placer.available_rect_before_wrap()
    }
    pub fn available_size_before_wrap(&self) -> Vec2 {
        self.available_rect_before_wrap().size()
    }
    pub fn allocate_space(&mut self, desired_size: Vec2) -> Rect {
        let frame_rect = self
            .placer
            .next_space(desired_size, self.spacing.item_spacing);
        let widget_rect = self.placer.justify_and_align(frame_rect, desired_size);
        self.placer
            .advance_after_rects(frame_rect, widget_rect, self.spacing.item_spacing);
        widget_rect
    }
    pub fn allocate_exact_size(&mut self, desired_size: Vec2) -> Rect {
        let rect = self.allocate_space(desired_size);
        self.placer.align_size_within_rect(desired_size, rect)
    }
    pub fn align_size_within_rect(&self, size: Vec2, outer: Rect) -> Rect {
        self.placer.align_size_within_rect(size, outer)
    }
    pub fn advance_cursor_after_rect(&mut self, rect: Rect) {
        self.placer
            .advance_after_rects(rect, rect, self.spacing.item_spacing);
    }
    pub fn set_max_width(&mut self, width: f32) {
        self.placer.set_max_width(width);
    }
    pub fn translate(&mut self, delta: Vec2) {
        self.placer.translate(delta);
    }

    pub fn set_max_height(&mut self, height: f32) {
        self.placer.set_max_height(height);
    }
    pub fn set_max_size(&mut self, size: Vec2) {
        self.set_max_width(size.x);
        self.set_max_height(size.y);
    }
    pub fn set_min_width(&mut self, width: f32) {
        self.placer.set_min_width(width);
    }
    pub fn set_min_height(&mut self, height: f32) {
        self.placer.set_min_height(height);
    }
    pub fn set_min_size(&mut self, size: Vec2) {
        self.set_min_width(size.x);
        self.set_min_height(size.y);
    }
    pub fn end_row(&mut self) {
        self.placer.end_row(self.spacing.item_spacing);
    }
    pub fn expand_to_include_rect(&mut self, rect: Rect) {
        self.placer.expand_to_include_rect(rect);
    }
    pub fn expand_to_include_x(&mut self, x: f32) {
        self.placer.expand_to_include_x(x);
    }
    pub fn expand_to_include_y(&mut self, y: f32) {
        self.placer.expand_to_include_y(y);
    }
    pub fn next_space(&self, child_size: Vec2) -> Rect {
        self.placer
            .next_space(child_size, self.spacing.item_spacing)
    }
}
