//! Application-owned styling for the example.

use teilbar_ui::{Padding, SurfaceStyle, Theme, UiFont, UiTextStyle};

/// The example's visual language. Teilbar itself has no fixed app style; this
/// lives here so the example can be restyled without touching Teilbar.
#[derive(Clone)]
pub struct DemoStyle {
    pub root: SurfaceStyle,
    pub header: SurfaceStyle,
    pub sidebar: SurfaceStyle,
    pub content: SurfaceStyle,
    pub status: SurfaceStyle,
    pub title: UiTextStyle,
    pub heading: UiTextStyle,
    pub body: UiTextStyle,
    pub muted: UiTextStyle,
    pub nav: UiTextStyle,
}

impl Default for DemoStyle {
    fn default() -> Self {
        let theme = Theme::default();
        Self {
            root: SurfaceStyle::filled(theme.extreme_bg)
                .with_padding(Padding::same(14.0))
                .with_gap(12.0)
                .with_corner(12.0),
            header: SurfaceStyle::raised(theme)
                .with_padding(Padding::symmetric(16.0, 14.0))
                .with_gap(4.0)
                .with_min_size(egui::vec2(0.0, 76.0))
                .with_corner(10.0),
            sidebar: SurfaceStyle::panel(theme)
                .with_padding(Padding::same(12.0))
                .with_gap(8.0)
                .with_min_size(egui::vec2(220.0, 0.0))
                .with_corner(10.0),
            content: SurfaceStyle::inset(theme)
                .with_padding(Padding::same(20.0))
                .with_gap(10.0),
            status: SurfaceStyle::bar(theme)
                .with_padding(Padding::symmetric(14.0, 8.0))
                .with_gap(18.0)
                .with_corner(8.0),
            title: UiTextStyle {
                font: UiFont::proportional(22.0),
                color: theme.text,
            },
            heading: UiTextStyle {
                font: UiFont::proportional(16.0),
                color: theme.text,
            },
            body: UiTextStyle {
                font: UiFont::proportional(12.5),
                color: theme.text,
            },
            muted: UiTextStyle {
                font: UiFont::proportional(12.0),
                color: theme.text_muted,
            },
            nav: UiTextStyle {
                font: UiFont::proportional(11.0),
                color: theme.text_muted,
            },
        }
    }
}
