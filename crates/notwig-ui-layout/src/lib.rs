//! No-paint, egui-compatible UI layout core.
//!
//! The layout and placer behavior is ported from egui 0.32. This crate owns
//! cursor movement, wrapping, alignment, justification, min/max sizing,
//! available-space calculation, a serializable visual tree, and placed scene
//! construction. Text measurement is supplied by the caller through
//! [`TextMeasurer`]; this crate does not depend on egui painting.

#![forbid(unsafe_code)]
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
    Axis, Length, Padding, PlacedKind, PlacedNode, Scene, SizePolicy, TextMeasurer, UiColor,
    UiFont, UiFontFamily, UiKind, UiNode, UiTextStyle,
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

    #[must_use]
    pub fn layout(&self) -> &Layout {
        self.placer.layout()
    }

    #[must_use]
    pub fn spacing(&self) -> Spacing {
        self.spacing
    }

    pub fn set_spacing(&mut self, spacing: Spacing) {
        self.spacing = spacing;
    }

    #[must_use]
    pub fn min_rect(&self) -> Rect {
        self.placer.min_rect()
    }

    #[must_use]
    pub fn min_size(&self) -> Vec2 {
        self.min_rect().size()
    }

    #[must_use]
    pub fn max_rect(&self) -> Rect {
        self.placer.max_rect()
    }

    #[must_use]
    pub fn cursor(&self) -> Rect {
        self.placer.cursor()
    }

    #[must_use]
    pub fn next_widget_position(&self) -> Pos2 {
        self.placer.next_widget_position()
    }

    #[must_use]
    pub fn available_size(&self) -> Vec2 {
        self.placer.available_size()
    }

    #[must_use]
    pub fn available_width(&self) -> f32 {
        self.available_size().x
    }

    #[must_use]
    pub fn available_height(&self) -> f32 {
        self.available_size().y
    }

    #[must_use]
    pub fn available_rect_before_wrap(&self) -> Rect {
        self.placer.available_rect_before_wrap()
    }

    #[must_use]
    pub fn available_size_before_wrap(&self) -> Vec2 {
        self.available_rect_before_wrap().size()
    }

    /// Allocate space for a widget and advance the cursor.
    #[must_use]
    pub fn allocate_space(&mut self, desired_size: Vec2) -> Rect {
        let frame_rect = self
            .placer
            .next_space(desired_size, self.spacing.item_spacing);
        let widget_rect = self.placer.justify_and_align(frame_rect, desired_size);
        self.placer
            .advance_after_rects(frame_rect, widget_rect, self.spacing.item_spacing);
        widget_rect
    }

    /// Allocate space for a widget, but return exactly `desired_size` centered
    /// within the allocated frame.
    #[must_use]
    pub fn allocate_exact_size(&mut self, desired_size: Vec2) -> Rect {
        let rect = self.allocate_space(desired_size);
        self.placer.align_size_within_rect(desired_size, rect)
    }

    /// Place a widget at an explicit rectangle and advance the cursor past it.
    pub fn advance_cursor_after_rect(&mut self, rect: Rect) {
        self.placer
            .advance_after_rects(rect, rect, self.spacing.item_spacing);
    }

    pub fn advance_cursor(&mut self, amount: f32) {
        self.placer.advance_cursor(amount);
    }

    pub fn set_max_width(&mut self, width: f32) {
        self.placer.set_max_width(width);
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

    pub fn set_row_height(&mut self, height: f32) {
        self.placer.set_row_height(height);
    }

    /// Applies cross-axis justification to an already reserved frame.
    #[must_use]
    pub fn justify_and_align(&self, frame: Rect, child_size: Vec2) -> Rect {
        self.placer.justify_and_align(frame, child_size)
    }

    /// Computes the next frame without advancing the cursor.
    #[must_use]
    pub fn next_space(&self, child_size: Vec2) -> Rect {
        self.placer
            .next_space(child_size, self.spacing.item_spacing)
    }
}
