// Ported from egui 0.32.3 (`egui/src/placer.rs`), Copyright egui developers.
// egui is licensed under MIT OR Apache-2.0.
//! Cursor-based layout placement, ported from egui's `Placer`.

use emath::{Pos2, Rect, Vec2, vec2};
use serde::{Deserialize, Serialize};

use super::layout::{Layout, Region};

/// Stateful layout cursor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placer {
    layout: Layout,
    region: Region,
}

impl Placer {
    pub fn new(max_rect: Rect, layout: Layout) -> Self {
        let region = layout.region_from_max_rect(max_rect);
        Self { layout, region }
    }

    #[must_use]
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    #[must_use]
    pub fn min_rect(&self) -> Rect {
        self.region.min_rect
    }

    #[must_use]
    pub fn max_rect(&self) -> Rect {
        self.region.max_rect
    }

    pub fn translate(&mut self, delta: Vec2) {
        self.region.min_rect = self.region.min_rect.translate(delta);
        self.region.max_rect = self.region.max_rect.translate(delta);
        self.region.cursor = self.region.cursor.translate(delta);
    }

    pub fn force_set_min_rect(&mut self, min_rect: Rect) {
        self.region.min_rect = min_rect;
    }

    #[must_use]
    pub fn cursor(&self) -> Rect {
        self.region.cursor
    }

    pub fn set_cursor(&mut self, cursor: Rect) {
        self.region.cursor = cursor;
    }

    #[must_use]
    pub fn align_size_within_rect(&self, size: Vec2, outer: Rect) -> Rect {
        self.layout.align_size_within_rect(size, outer)
    }

    #[must_use]
    pub fn available_rect_before_wrap(&self) -> Rect {
        self.layout.available_rect_before_wrap(&self.region)
    }

    #[must_use]
    pub fn available_size(&self) -> Vec2 {
        self.layout.available_size(&self.region)
    }

    #[must_use]
    pub fn next_space(&self, child_size: Vec2, item_spacing: Vec2) -> Rect {
        debug_assert!(
            0.0 <= child_size.x && 0.0 <= child_size.y,
            "Negative child size: {child_size:?}"
        );
        self.region.sanity_check();
        self.layout
            .next_frame(&self.region, child_size, item_spacing)
    }

    #[must_use]
    pub fn next_widget_position(&self) -> Pos2 {
        self.layout.next_widget_position(&self.region)
    }

    #[must_use]
    pub fn justify_and_align(&self, rect: Rect, child_size: Vec2) -> Rect {
        debug_assert!(!rect.any_nan(), "rect: {rect:?}");
        debug_assert!(!child_size.any_nan(), "child_size is NaN: {child_size:?}");
        self.layout.justify_and_align(rect, child_size)
    }

    pub fn advance_cursor(&mut self, amount: f32) {
        self.layout.advance_cursor(&mut self.region, amount);
    }

    pub fn advance_after_rects(&mut self, frame_rect: Rect, widget_rect: Rect, item_spacing: Vec2) {
        debug_assert!(!frame_rect.any_nan(), "frame_rect: {frame_rect:?}");
        debug_assert!(
            !widget_rect.any_nan(),
            "widget_rect is NaN: {widget_rect:?}"
        );
        self.region.sanity_check();
        self.layout.advance_after_rects(
            &mut self.region.cursor,
            frame_rect,
            widget_rect,
            item_spacing,
        );
        self.expand_to_include_rect(frame_rect);
        self.region.sanity_check();
    }

    pub fn end_row(&mut self, item_spacing: Vec2) {
        self.layout.end_row(&mut self.region, item_spacing);
    }

    pub fn set_row_height(&mut self, height: f32) {
        self.layout.set_row_height(&mut self.region, height);
    }

    pub fn expand_to_include_rect(&mut self, rect: Rect) {
        self.region.expand_to_include_rect(rect);
    }

    pub fn expand_to_include_x(&mut self, x: f32) {
        self.region.expand_to_include_x(x);
    }

    pub fn expand_to_include_y(&mut self, y: f32) {
        self.region.expand_to_include_y(y);
    }

    #[must_use]
    pub fn next_widget_space_ignore_wrap_justify(&self, size: Vec2) -> Rect {
        self.layout
            .next_widget_space_ignore_wrap_justify(&self.region, size)
    }

    pub fn set_max_width(&mut self, width: f32) {
        let rect = self.next_widget_space_ignore_wrap_justify(vec2(width, 0.0));
        let region = &mut self.region;
        region.max_rect.min.x = rect.min.x;
        region.max_rect.max.x = rect.max.x;
        region.max_rect |= region.min_rect;

        region.cursor.min.x = region.max_rect.min.x;
        region.cursor.max.x = region.max_rect.max.x;
        region.sanity_check();
    }

    pub fn set_max_height(&mut self, height: f32) {
        let rect = self.next_widget_space_ignore_wrap_justify(vec2(0.0, height));
        let region = &mut self.region;
        region.max_rect.min.y = rect.min.y;
        region.max_rect.max.y = rect.max.y;
        region.max_rect |= region.min_rect;

        region.cursor.min.y = region.max_rect.min.y;
        region.cursor.max.y = region.max_rect.max.y;
        region.sanity_check();
    }

    pub fn set_min_width(&mut self, width: f32) {
        if width <= 0.0 {
            return;
        }
        let rect = self.next_widget_space_ignore_wrap_justify(vec2(width, 0.0));
        self.region.expand_to_include_x(rect.min.x);
        self.region.expand_to_include_x(rect.max.x);
    }

    pub fn set_min_height(&mut self, height: f32) {
        if height <= 0.0 {
            return;
        }
        let rect = self.next_widget_space_ignore_wrap_justify(vec2(0.0, height));
        self.region.expand_to_include_y(rect.min.y);
        self.region.expand_to_include_y(rect.max.y);
    }
}
