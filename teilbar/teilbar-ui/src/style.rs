//! Reusable surface styling for Teilbar applications.

use egui::Vec2;
use serde::{Deserialize, Serialize};

use crate::Theme;
use crate::ui_layout::{Padding, UiColor, UiFont, UiTextStyle};

/// Visual treatment for one builder surface.
///
/// A surface paints a filled and/or stroked rounded rectangle behind its
/// content. The builder's padding and gap are part of the style so an
/// application can describe headers, sidebars, cards, and status bars without
/// hard-coding layout numbers at every call site.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceStyle {
    /// Optional fill color.
    pub fill: Option<UiColor>,
    /// Optional stroke color and width.
    pub stroke: Option<(UiColor, f32)>,
    /// Corner radius in points.
    pub corner_radius: f32,
    /// Inner padding.
    pub padding: Padding,
    /// Gap between children for column/row constructors.
    pub gap: f32,
    /// Optional minimum surface size.
    pub min_size: Option<Vec2>,
}

impl Default for SurfaceStyle {
    fn default() -> Self {
        Self {
            fill: None,
            stroke: None,
            corner_radius: 0.0,
            padding: Padding::ZERO,
            gap: 4.0,
            min_size: None,
        }
    }
}

impl SurfaceStyle {
    /// Creates an unstyled surface.
    #[must_use]
    pub const fn plain() -> Self {
        Self {
            fill: None,
            stroke: None,
            corner_radius: 0.0,
            padding: Padding::ZERO,
            gap: 4.0,
            min_size: None,
        }
    }

    /// Creates a filled surface.
    #[must_use]
    pub const fn filled(color: UiColor) -> Self {
        Self {
            fill: Some(color),
            ..Self::plain()
        }
    }

    /// Creates an outlined surface.
    #[must_use]
    pub const fn outlined(color: UiColor, width: f32) -> Self {
        Self {
            stroke: Some((color, width)),
            ..Self::plain()
        }
    }

    /// A raised panel surface.
    #[must_use]
    pub fn raised(theme: Theme) -> Self {
        Self {
            fill: Some(theme.panel_light),
            stroke: Some((theme.grid, 1.0)),
            corner_radius: 8.0,
            padding: Padding::same(12.0),
            gap: 6.0,
            min_size: None,
        }
    }

    /// A base panel surface.
    #[must_use]
    pub fn panel(theme: Theme) -> Self {
        Self {
            fill: Some(theme.panel),
            stroke: Some((theme.grid, 1.0)),
            corner_radius: 8.0,
            padding: Padding::same(12.0),
            gap: 6.0,
            min_size: None,
        }
    }

    /// A recessed content surface.
    #[must_use]
    pub fn inset(theme: Theme) -> Self {
        Self {
            fill: Some(theme.extreme_bg),
            stroke: Some((theme.grid, 1.0)),
            corner_radius: 8.0,
            padding: Padding::same(16.0),
            gap: 8.0,
            min_size: None,
        }
    }

    /// A bar surface, suitable for headers and status rows.
    #[must_use]
    pub fn bar(theme: Theme) -> Self {
        Self {
            fill: Some(theme.app_bar),
            stroke: Some((theme.grid, 1.0)),
            corner_radius: 6.0,
            padding: Padding::symmetric(12.0, 8.0),
            gap: 12.0,
            min_size: None,
        }
    }

    /// Replaces the fill.
    #[must_use]
    pub const fn with_fill(mut self, color: UiColor) -> Self {
        self.fill = Some(color);
        self
    }

    /// Replaces the stroke.
    #[must_use]
    pub const fn with_stroke(mut self, color: UiColor, width: f32) -> Self {
        self.stroke = Some((color, width));
        self
    }

    /// Replaces the corner radius.
    #[must_use]
    pub const fn with_corner(mut self, radius: f32) -> Self {
        self.corner_radius = radius;
        self
    }

    /// Replaces the inner padding.
    #[must_use]
    pub const fn with_padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    /// Replaces the child gap.
    #[must_use]
    pub const fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Sets a minimum surface size.
    #[must_use]
    pub const fn with_min_size(mut self, size: Vec2) -> Self {
        self.min_size = Some(size);
        self
    }

    /// Builds a title text style from the theme.
    #[must_use]
    pub fn title(theme: Theme) -> UiTextStyle {
        UiTextStyle {
            font: UiFont::proportional(20.0),
            color: theme.text,
        }
    }

    /// Builds a section-heading text style from the theme.
    #[must_use]
    pub fn heading(theme: Theme) -> UiTextStyle {
        UiTextStyle {
            font: UiFont::proportional(15.0),
            color: theme.text,
        }
    }

    /// Builds a muted body text style from the theme.
    #[must_use]
    pub fn muted(theme: Theme) -> UiTextStyle {
        UiTextStyle {
            font: UiFont::proportional(12.5),
            color: theme.text_muted,
        }
    }
}
