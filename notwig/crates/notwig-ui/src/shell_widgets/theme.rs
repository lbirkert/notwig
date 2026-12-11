#![allow(dead_code)]

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
};

pub use crate::palette::*;

const GEIST_FAMILIES: [(&str, &str); 5] = [
    ("geist_regular", "Geist"),
    ("geist_medium", "Geist Medium"),
    ("geist_semibold", "Geist SemiBold"),
    ("geist_bold", "Geist Bold"),
    ("geist_black", "Geist Black"),
];

pub fn app_title_font(ctx: &egui::Context, size: f32) -> FontId {
    custom_font(ctx, "Geist Black", size)
}

/// Named font families are installed asynchronously by egui. During the first
/// frame (or in tests that never configure the context) fall back to the
/// proportional family so rendering never depends on install timing.
pub fn custom_font(ctx: &egui::Context, family: &str, size: f32) -> FontId {
    let named = FontFamily::Name(family.into());
    if ctx.fonts(|fonts| fonts.families().contains(&named)) {
        FontId::new(size, named)
    } else {
        FontId::proportional(size)
    }
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL_LIGHT;
    visuals.window_stroke = Stroke::new(1.0_f32, GRID_STRONG);
    visuals.extreme_bg_color = Color32::from_rgb(16, 16, 18);
    visuals.faint_bg_color = LANE;
    visuals.selection.bg_fill = ACCENT_DIM;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.inactive.bg_fill = PANEL_LIGHT;
    visuals.widgets.inactive.weak_bg_fill = PANEL_LIGHT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(54, 54, 60);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(54, 54, 60);
    visuals.widgets.active.bg_fill = ACCENT_DIM;
    visuals.widgets.active.weak_bg_fill = ACCENT_DIM;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, GRID);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    // Buttons and combo boxes share the same rounded, outlined treatment so a
    // dropdown reads as a button that opens a list.
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.noninteractive,
    ] {
        widget.corner_radius = CornerRadius::same(5);
    }
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, GRID);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, GRID_STRONG);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    // The title bar of default egui windows uses this fill when the window
    // frame is not overridden, so it matches the application header.
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.open.weak_bg_fill = APP_BAR;
    visuals.widgets.open.corner_radius = CornerRadius::same(5);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, GRID_STRONG);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.slider_width = 120.0;
    style.spacing.interact_size.y = 24.0;
    style.spacing.combo_width = 180.0;
    // Compact window chrome; the header color is set through
    // `widgets.open.weak_bg_fill` above.
    style.spacing.window_margin = egui::Margin::symmetric(8, 4);
    style.spacing.menu_margin = egui::Margin::symmetric(6, 4);
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(10.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(12.5, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(12.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.0, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(18.0, FontFamily::Proportional),
    );
    ctx.set_style(style);
}

const FONT_SOURCES: &[(&str, &[u8])] = &[
    (
        "geist_regular",
        include_bytes!("../../assets/fonts/Geist-Regular.ttf"),
    ),
    (
        "geist_medium",
        include_bytes!("../../assets/fonts/Geist-Medium.ttf"),
    ),
    (
        "geist_semibold",
        include_bytes!("../../assets/fonts/Geist-SemiBold.ttf"),
    ),
    (
        "geist_bold",
        include_bytes!("../../assets/fonts/Geist-Bold.ttf"),
    ),
    (
        "geist_black",
        include_bytes!("../../assets/fonts/Geist-Black.ttf"),
    ),
    (
        "geist_mono_regular",
        include_bytes!("../../assets/fonts/GeistMono-Regular.ttf"),
    ),
    (
        "geist_mono_medium",
        include_bytes!("../../assets/fonts/GeistMono-Medium.ttf"),
    ),
    ("lucide", include_bytes!("../../assets/fonts/lucide.ttf")),
];

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // Keep epaint's default glyph coverage as a fallback: several UI symbols
    // (power, arrows, geometric shapes) are not in Geist or Lucide. Without a
    // fallback that contains '?' epaint logs a missing-glyph warning and draws
    // an empty glyph.
    let default_proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let default_monospace = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    for (key, bytes) in FONT_SOURCES {
        fonts
            .font_data
            .insert((*key).into(), FontData::from_static(bytes).into());
    }

    let proportional_fonts = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional_fonts.insert(0, "geist_regular".into());
    // Keep Lucide available as a fallback for icon glyphs in text.
    proportional_fonts.insert(1, "lucide".into());

    let monospace_fonts = fonts.families.entry(FontFamily::Monospace).or_default();
    monospace_fonts.insert(0, "geist_mono_regular".into());
    monospace_fonts.insert(1, "geist_mono_medium".into());
    monospace_fonts.insert(2, "lucide".into());

    // Icons use this family directly because text fonts may map private-use
    // code points, which would otherwise render the wrong glyphs.
    fonts
        .families
        .insert(FontFamily::Name("Lucide".into()), vec!["lucide".into()]);

    for (key, name) in GEIST_FAMILIES {
        let mut family = vec![key.into()];
        family.extend(
            default_proportional
                .iter()
                .chain(default_monospace.iter())
                .filter(|font| *font != key)
                .cloned(),
        );
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    let lucide_family = fonts
        .families
        .entry(FontFamily::Name("Lucide".into()))
        .or_default();
    for font in default_proportional.iter().chain(default_monospace.iter()) {
        if !lucide_family.contains(font) {
            lucide_family.push(font.clone());
        }
    }

    ctx.set_fonts(fonts);
}

/// Builds host font/theme assets for the guest `UiBuilder` layout engine.
#[must_use]
pub fn ui_assets(version: u64, pixels_per_point: f32) -> crate::UiAssets {
    use teilbar_ui::{UiAssets, UiFontAsset, UiFontFamilyAsset};

    let fonts = FONT_SOURCES
        .iter()
        .map(|(name, data)| UiFontAsset {
            name: (*name).to_owned(),
            data: data.to_vec(),
            index: 0,
        })
        .collect();
    let defaults = FontDefinitions::default();
    let default_proportional = defaults
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let default_monospace = defaults
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    let mut fallbacks: Vec<String> = default_proportional
        .iter()
        .chain(default_monospace.iter())
        .cloned()
        .collect();
    fallbacks.dedup();
    let with_fallbacks = |mut names: Vec<String>| {
        for font in &fallbacks {
            if !names.contains(font) {
                names.push(font.clone());
            }
        }
        names
    };
    let mut families = vec![
        UiFontFamilyAsset {
            name: "Proportional".into(),
            fonts: with_fallbacks(vec!["geist_regular".into(), "lucide".into()]),
        },
        UiFontFamilyAsset {
            name: "Monospace".into(),
            fonts: with_fallbacks(vec![
                "geist_mono_regular".into(),
                "geist_mono_medium".into(),
                "lucide".into(),
            ]),
        },
        UiFontFamilyAsset {
            name: "Lucide".into(),
            fonts: with_fallbacks(vec!["lucide".into()]),
        },
    ];
    for (key, name) in GEIST_FAMILIES {
        families.push(UiFontFamilyAsset {
            name: name.into(),
            fonts: with_fallbacks(vec![key.into(), "geist_regular".into(), "lucide".into()]),
        });
    }
    UiAssets {
        version,
        pixels_per_point,
        theme: crate::Theme::default(),
        fonts,
        families,
    }
}
