//! Regressions for the Lucide font binding across a host frame.

use egui::{FontFamily, RawInput, Rect, pos2, vec2};
use notwig_ext_core::ui_layout::{TextMeasurer, UiFont, UiFontFamily, UiTextStyle};
use teilbar_ui::UiHost;

#[test]
fn lucide_font_stays_bound_when_a_host_frame_is_painted() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 120.0));
    let mut host = UiHost::new(ctx.clone());

    let _ = ctx.run(RawInput::default(), |ctx| {
        host.show(ctx, rect, |mut builder| {
            notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
            builder.label_with_style(
                "icon glyph",
                UiTextStyle {
                    font: UiFont {
                        family: UiFontFamily::Name("Lucide".to_owned()),
                        size: 14.0,
                    },
                    ..UiTextStyle::default()
                },
            );
            builder
        });
    });

    // Force epaint to shape/tessellate the produced shapes. An unbound
    // `FontFamily::Name("Lucide")` panics here.
    let _ = ctx.run(RawInput::default(), |_| {});
}

#[test]
fn renderer_falls_back_when_a_named_family_is_not_bound() {
    // A bare egui context has no "Lucide" family. The renderer must not panic
    // during shape creation or tessellation.
    let ctx = egui::Context::default();
    let _ = ctx.run(RawInput::default(), |_| {});
    let renderer = notwig_ui::Renderer::new(ctx);
    let font = UiFont {
        family: UiFontFamily::Name("Lucide".to_owned()),
        size: 14.0,
    };
    let size = renderer.measure("glyph", &font, f32::INFINITY);
    assert!(size.x > 0.0);
}

#[test]
fn debug_bound_families() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    ctx.fonts(|fonts| {
        for name in ["Lucide", "Geist Black", "Geist"] {
            println!(
                "{name}: {}",
                fonts.families().contains(&FontFamily::Name(name.into()))
            );
        }
    });
}

#[test]
fn symbols_missing_from_geist_render_without_warnings() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let renderer = notwig_ui::Renderer::new(ctx);
    let font = UiFont {
        family: UiFontFamily::Name("Geist".to_owned()),
        size: 14.0,
    };
    assert!(renderer.measure("⏻ ○ ▶ →", &font, f32::INFINITY).x > 0.0);
    let glyph_font = UiFont {
        family: UiFontFamily::Name("Lucide".to_owned()),
        size: 14.0,
    };
    assert!(renderer.measure("\u{e13c}?", &glyph_font, f32::INFINITY).x > 0.0);
}
