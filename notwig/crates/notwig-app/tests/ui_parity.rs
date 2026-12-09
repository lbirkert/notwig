//! Layout parity checks against egui's own widgets.
//!
//! These are the deterministic pre-pixel checks: a rendered-image comparison
//! can build on the same fixtures once the headless raster harness lands.

#![allow(unused_must_use)]
use egui::{Align, Layout, RawInput, Rect, pos2, vec2};
use notwig_contracts::UiBuilder;
use notwig_ext_core::UiInput;

fn screen() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))
}

fn egui_button_rect(ctx: &egui::Context) -> Rect {
    let mut rect = Rect::NOTHING;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            ..Default::default()
        },
        |ctx| {
            let mut ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::new("reference"),
                egui::UiBuilder::new()
                    .max_rect(screen())
                    .layout(Layout::top_down(Align::LEFT)),
            );
            rect = ui.button("Click me").rect;
        },
    );
    rect
}

fn builder_button_rect(ctx: &egui::Context) -> Rect {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    let mut builder = UiBuilder::new(screen(), UiInput::default());
    let mut column = builder.column(0.0, notwig_ext_core::ui_layout::Padding::ZERO);
    let rect = column.button_with_id("parity.button", "Click me").rect;
    column.set_min_size(screen().size());
    builder.add(column);
    rect
}

#[test]
fn button_rect_matches_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    assert_eq!(builder_button_rect(&ctx), egui_button_rect(&ctx));
}

fn egui_label_rect(ctx: &egui::Context, text: &str) -> Rect {
    let mut rect = Rect::NOTHING;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            ..Default::default()
        },
        |ctx| {
            let mut ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::new("reference.label"),
                egui::UiBuilder::new()
                    .max_rect(screen())
                    .layout(Layout::top_down(Align::LEFT)),
            );
            rect = ui.label(text).rect;
        },
    );
    rect
}

fn find_label(node: &notwig_ext_core::ui_layout::PlacedNode, text: &str) -> Option<Rect> {
    if let notwig_ext_core::ui_layout::PlacedKind::Label {
        text: node_text, ..
    } = &node.kind
        && node_text == text
    {
        return Some(node.rect);
    }
    node.children
        .iter()
        .find_map(|child| find_label(child, text))
}

fn builder_label_rect(ctx: &egui::Context, text: &str) -> Rect {
    let renderer = notwig_app::ui_renderer::Renderer::new(ctx.clone());
    let mut builder = UiBuilder::new(screen(), UiInput::default());
    builder.label(text);
    let scene = renderer.layout(&builder.finish(), screen().size());
    find_label(&scene.root, text).expect("label")
}

#[test]
fn wrapped_label_rect_matches_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    let text = "This is a long paragraph that must wrap across several lines without overlapping the controls below it.";
    assert_eq!(builder_label_rect(&ctx, text), egui_label_rect(&ctx, text));
}

fn egui_rect(ctx: &egui::Context, id: &str, mut build: impl FnMut(&mut egui::Ui)) -> Rect {
    let mut rect = Rect::NOTHING;
    let _ = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            ..Default::default()
        },
        |ctx| {
            let mut ui = egui::Ui::new(
                ctx.clone(),
                egui::Id::new(id),
                egui::UiBuilder::new()
                    .max_rect(screen())
                    .layout(Layout::top_down(Align::LEFT)),
            );
            build(&mut ui);
            rect = ui.min_rect();
        },
    );
    rect
}

fn builder_rect(ctx: &egui::Context, build: impl FnOnce(&mut UiBuilder)) -> Rect {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    let mut builder = UiBuilder::new(screen(), UiInput::default());
    build(&mut builder);
    let renderer = notwig_app::ui_renderer::Renderer::new(ctx.clone());
    let scene = renderer.layout(&builder.finish(), screen().size());
    scene.root.rect
}

#[test]
fn checkbox_rect_matches_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let mut checked = false;
    let reference = egui_rect(&ctx, "cb", |ui| {
        ui.checkbox(&mut checked, "Checkbox");
    });
    let builder = builder_rect(&ctx, |ui| {
        notwig_ui::widgets::checkbox(ui, "cb", "Checkbox", &mut checked);
    });
    assert_eq!(builder, reference);
}

#[test]
fn slider_rect_matches_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let mut value = 0.5;
    let reference = egui_rect(&ctx, "slider", |ui| {
        ui.add(egui::Slider::new(&mut value, 0.0..=1.0).show_value(false));
    });
    let builder = builder_rect(&ctx, |ui| {
        notwig_ui::widgets::slider(ui, "slider", &mut value, 0.0, 1.0, 120.0);
    });
    assert_eq!(builder, reference);
}

#[test]
fn progress_and_spinner_rects_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference_progress = egui_rect(&ctx, "progress", |ui| {
        ui.add(egui::ProgressBar::new(0.5).desired_width(220.0));
    });
    let builder_progress = builder_rect(&ctx, |ui| {
        notwig_ui::widgets::progress_bar(ui, "progress", 0.5, 220.0);
    });
    assert_eq!(builder_progress, reference_progress);

    let reference_spinner = egui_rect(&ctx, "spinner", |ui| {
        ui.spinner();
    });
    let builder_spinner = builder_rect(&ctx, |ui| {
        notwig_ui::widgets::spinner(ui, "spinner", 24.0);
    });
    assert_eq!(builder_spinner, reference_spinner);
}

#[test]
fn radio_rect_matches_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = egui_rect(&ctx, "radio", |ui| {
        let _ = ui.radio(false, "Choice");
    });
    let builder = builder_rect(&ctx, |ui| {
        notwig_ui::widgets::radio_button(ui, "radio", "Choice", false);
    });
    assert_eq!(builder, reference);
}
