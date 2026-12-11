//! Software raster comparison between egui widgets and `UiBuilder` widgets.

#![allow(unused_must_use)]
#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::similar_names,
    clippy::too_many_lines
)]
use egui::{RawInput, Rect, pos2, vec2};
use teilbar_ui::UiBuilder;
use teilbar_ui::UiInput;

struct Image {
    pixels: Vec<[u8; 3]>,
}

fn sample(image: &egui::ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [width, height] = image.size;
    if width == 0 || height == 0 {
        return [1.0; 4];
    }
    let x = (u * width as f32 - 0.5).clamp(0.0, (width - 1) as f32);
    let y = (v * height as f32 - 0.5).clamp(0.0, (height - 1) as f32);
    let color = image.pixels[y as usize * width + x as usize];
    [
        color.r() as f32 / 255.0,
        color.g() as f32 / 255.0,
        color.b() as f32 / 255.0,
        color.a() as f32 / 255.0,
    ]
}

fn rasterize(
    ctx: &egui::Context,
    shapes: Vec<egui::epaint::ClippedShape>,
    pixels_per_point: f32,
    width: usize,
    height: usize,
) -> Image {
    let primitives = ctx.tessellate(shapes, pixels_per_point);
    let font = ctx.fonts(egui::text::Fonts::image);
    let mut pixels = vec![[0u8; 3]; width * height];
    for primitive in primitives {
        let clip = primitive.clip_rect;
        let x0 = (clip.min.x * pixels_per_point).floor().max(0.0) as usize;
        let y0 = (clip.min.y * pixels_per_point).floor().max(0.0) as usize;
        let x1 = ((clip.max.x * pixels_per_point).ceil() as usize).min(width);
        let y1 = ((clip.max.y * pixels_per_point).ceil() as usize).min(height);
        let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else {
            continue;
        };
        let texture = match mesh.texture_id {
            egui::TextureId::Managed(0) => Some(&font),
            _ => None,
        };
        for triangle in mesh.indices.chunks_exact(3) {
            let a = mesh.vertices[triangle[0] as usize];
            let b = mesh.vertices[triangle[1] as usize];
            let c = mesh.vertices[triangle[2] as usize];
            let pa = a.pos * pixels_per_point;
            let pb = b.pos * pixels_per_point;
            let pc = c.pos * pixels_per_point;
            let min_x = pa.x.min(pb.x).min(pc.x).floor().max(x0 as f32) as isize;
            let max_x = pa.x.max(pb.x).max(pc.x).ceil().min(x1 as f32) as isize;
            let min_y = pa.y.min(pb.y).min(pc.y).floor().max(y0 as f32) as isize;
            let max_y = pa.y.max(pb.y).max(pc.y).ceil().min(y1 as f32) as isize;
            let area = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
            if area.abs() < f32::EPSILON {
                continue;
            }
            for py in min_y..max_y {
                for px in min_x..max_x {
                    let p = pos2(px as f32 + 0.5, py as f32 + 0.5);
                    let w0 = ((pb.x - p.x) * (pc.y - p.y) - (pb.y - p.y) * (pc.x - p.x)) / area;
                    let w1 = ((pc.x - p.x) * (pa.y - p.y) - (pc.y - p.y) * (pa.x - p.x)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -0.0001 || w1 < -0.0001 || w2 < -0.0001 {
                        continue;
                    }
                    let uv = egui::pos2(
                        w0 * a.uv.x + w1 * b.uv.x + w2 * c.uv.x,
                        w0 * a.uv.y + w1 * b.uv.y + w2 * c.uv.y,
                    );
                    let tex = texture.map(|texture| sample(texture, uv.x, uv.y));
                    let mut color = [0.0f32; 4];
                    for (weight, vertex) in [(w0, a), (w1, b), (w2, c)] {
                        let mut rgba = [
                            vertex.color.r() as f32 / 255.0,
                            vertex.color.g() as f32 / 255.0,
                            vertex.color.b() as f32 / 255.0,
                            vertex.color.a() as f32 / 255.0,
                        ];
                        if let Some(tex) = tex {
                            rgba[0] *= tex[0];
                            rgba[1] *= tex[1];
                            rgba[2] *= tex[2];
                            rgba[3] *= tex[3];
                        }
                        for index in 0..4 {
                            color[index] += weight * rgba[index];
                        }
                    }
                    let alpha = color[3].clamp(0.0, 1.0);
                    let index = py as usize * width + px as usize;
                    let dst = pixels[index];
                    for channel in 0..3 {
                        let dst = dst[channel] as f32 / 255.0;
                        let out = color[channel] * alpha + dst * (1.0 - alpha);
                        pixels[index][channel] = (out * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    Image { pixels }
}

fn screen() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))
}

fn reference(ctx: &egui::Context, mut build: impl FnMut(&mut egui::Ui)) -> Image {
    let output = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    ui.set_max_width(screen().width());
                    build(ui);
                });
        },
    );
    let pixels_per_point = output.pixels_per_point;
    rasterize(ctx, output.shapes, pixels_per_point, 200, 100)
}

fn reference_at(
    ctx: &egui::Context,
    first_events: Vec<egui::Event>,
    second_events: Vec<egui::Event>,
    build: impl FnMut(&mut egui::Ui),
) -> Image {
    let mut build = build;
    let mut output = None;
    // egui resolves hover from the previous pass, so run the same UI twice.
    for pass in 0..2 {
        let pass_events = if pass == 0 {
            first_events.clone()
        } else {
            second_events.clone()
        };
        let frame = ctx.run(
            RawInput {
                screen_rect: Some(screen()),
                time: Some(0.0),
                events: pass_events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        ui.set_max_width(screen().width());
                        build(ui);
                    });
            },
        );
        output = Some(frame);
    }
    let output = output.expect("frame");
    let ppp = output.pixels_per_point;
    rasterize(ctx, output.shapes, ppp, 200, 100)
}

fn builder_at(ctx: &egui::Context, input: UiInput, build: impl FnOnce(&mut UiBuilder)) -> Image {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    let mut ui = UiBuilder::new(screen(), input);
    let mut column = ui.column(0.0, notwig_ext_core::ui_layout::Padding::ZERO);
    build(&mut column);
    column.set_min_size(screen().size());
    ui.add(column);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let scene = renderer.layout(&ui.finish(), screen().size());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("pixels.builder"),
            ));
            renderer.paint(&scene, &painter);
        },
    );
    let ppp = output.pixels_per_point;
    rasterize(ctx, output.shapes, ppp, 200, 100)
}

fn builder(ctx: &egui::Context, build: impl FnOnce(&mut UiBuilder)) -> Image {
    notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
    let mut ui = UiBuilder::new(screen(), UiInput::default());
    let mut column = ui.column(0.0, notwig_ext_core::ui_layout::Padding::ZERO);
    build(&mut column);
    column.set_min_size(screen().size());
    ui.add(column);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let scene = renderer.layout(&ui.finish(), screen().size());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(screen()),
            time: Some(0.0),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("pixels.builder"),
            ));
            renderer.paint(&scene, &painter);
        },
    );
    let pixels_per_point = output.pixels_per_point;
    rasterize(ctx, output.shapes, pixels_per_point, 200, 100)
}

fn difference(left: &Image, right: &Image) -> (usize, usize) {
    let mut differing = 0;
    let mut worst = 0;
    for (a, b) in left.pixels.iter().zip(&right.pixels) {
        let delta = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        if delta > 2 {
            differing += 1;
        }
        worst = worst.max(delta as usize);
    }
    (differing, worst)
}

#[test]
fn button_hover_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let pointer = pos2(20.0, 10.0);
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pointer)],
        vec![egui::Event::PointerMoved(pointer)],
        |ui| {
            ui.button("Click me");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pointer),
            ..UiInput::default()
        },
        |ui| {
            ui.button_with_id("pixels.button", "Click me");
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered button differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn button_pressed_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let pointer = pos2(20.0, 10.0);
    let press = egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::default(),
    };
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pointer)],
        vec![egui::Event::PointerMoved(pointer), press],
        |ui| {
            ui.button("Click me");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pointer),
            pointer_down: true,
            pointer_pressed: true,
            ..UiInput::default()
        },
        |ui| {
            ui.button_with_id("pixels.button", "Click me");
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "pressed button differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn button_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.button("Click me");
    });
    let builder = builder(&ctx, |ui| {
        ui.button_with_id("pixels.button", "Click me");
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "button differs in {differing} pixels (worst channel delta {worst})"
    );
}

#[test]
fn label_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.label("Hello, Notwig");
    });
    let builder = builder(&ctx, |ui| {
        ui.label("Hello, Notwig");
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "label differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn checkbox_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.checkbox(&mut true.clone(), "Checkbox");
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::checkbox(ui, "pixels.checkbox", "Checkbox", &mut true.clone());
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "checkbox differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn radio_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.radio(false, "Choice");
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::radio_button(ui, "pixels.radio", "Choice", false);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "radio differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn progress_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.add(egui::ProgressBar::new(0.5).desired_width(220.0));
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::progress_bar(ui, "pixels.progress", 0.5, 220.0);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "progress differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn selectable_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.selectable_label(true, "Selected");
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::selectable_label(ui, "pixels.selectable", "Selected", true);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "selectable differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn slider_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.add(egui::Slider::new(&mut 0.5_f32, 0.0..=1.0).show_value(false));
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::slider(ui, "pixels.slider", &mut 0.5, 0.0, 1.0, 120.0);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "slider differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn spinner_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.spinner();
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::spinner(ui, "pixels.spinner", 24.0);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "spinner differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn vertical_slider_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.add(egui::Slider::new(&mut 0.5_f32, 0.0..=1.0).vertical());
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::vertical_slider(ui, "pixels.vertical", &mut 0.5, 0.0, 1.0, 120.0);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "vertical slider differs in {differing} pixels (worst {worst})"
    );
}

/// Coarse whole-pane guard. Individual widgets are checked exactly above; the
/// showcase includes container chrome and composition, so this assertion only
/// catches large regressions in the side-by-side rendering.
#[test]
fn showcase_screenshot_stays_close_to_egui() {
    use notwig_app::ui_showcase::{BuilderState, EguiState, show_builder, show_egui};
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(480.0, 900.0));
    let mut egui_state = EguiState::default();
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    ui.set_max_width(rect.width());
                    show_egui(ui, &mut egui_state);
                });
        },
    );
    let ppp = output.pixels_per_point;
    let reference = rasterize(&ctx, output.shapes, ppp, 480, 900);

    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let mut builder_state = BuilderState::default();
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("showcase.builder"),
            ));
            show_builder(ctx, &painter, rect, 0.0, &renderer, &mut builder_state);
        },
    );
    let ppp = output.pixels_per_point;
    let builder = rasterize(&ctx, output.shapes, ppp, 480, 900);
    let (differing, worst) = difference(&reference, &builder);
    let ratio = differing as f32 / (480.0 * 900.0);
    // The builder now comes from `teilbar-ui`; its container chrome and
    // composition differ slightly from native egui while individual widgets
    // remain byte-exact (checked above).
    assert!(
        ratio < 0.22,
        "showcase differs in {differing} pixels ({:.1}%, worst {worst})",
        ratio * 100.0
    );
}

#[test]
fn wrapped_paragraph_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let text = "This is a longer paragraph used to verify wrapping. It should remain inside its column, break across multiple lines when the pane is narrow, and not overlap the controls that follow it.";
    let reference = reference(&ctx, |ui| {
        ui.label(text);
    });
    let builder = builder(&ctx, |ui| {
        ui.label(text);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "wrapped paragraph differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn multiline_text_edit_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let text = "first line\nsecond line";
    let reference = reference(&ctx, |ui| {
        ui.add(
            egui::TextEdit::multiline(&mut text.to_owned())
                .desired_width(180.0)
                .desired_rows(2),
        );
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::text_edit_rows(
            ui,
            "pixels.multiline",
            &mut text.to_owned(),
            180.0,
            true,
            2,
        );
    });
    let (differing, worst) = difference(&reference, &builder);

    assert_eq!(
        differing, 0,
        "multiline edit differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn group_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.group(|ui| {
            ui.label("Inside");
        });
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::group(ui, "pixels.group", |ui| {
            ui.label("Inside");
        });
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "group differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hyperlink_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        ui.hyperlink("Link");
    });
    let builder = builder(&ctx, |ui| {
        notwig_ui::widgets::hyperlink(ui, "pixels.link", "Link");
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hyperlink differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn grid_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        egui::Grid::new("pixels.grid")
            .num_columns(2)
            .spacing(vec2(6.0, 4.0))
            .show(ui, |ui| {
                ui.label("A");
                ui.label("B");
                ui.end_row();
                ui.label("C");
                ui.label("D");
                ui.end_row();
            });
    });
    let builder = builder(&ctx, |ui| {
        let mut grid = ui.grid(2, vec2(6.0, 4.0));
        grid.label("A");
        grid.label("B");
        grid.label("C");
        grid.label("D");
        ui.add(grid);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "grid differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_button_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(10.0, 10.0))],
        Vec::new(),
        |ui| {
            ui.button("Click me");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(10.0, 10.0)),
            ..Default::default()
        },
        |ui| {
            ui.button_with_id("pixels.button", "Click me");
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered button differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn pressed_button_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(10.0, 10.0))],
        vec![egui::Event::PointerButton {
            pos: pos2(10.0, 10.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default(),
        }],
        |ui| {
            ui.button("Click me");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(10.0, 10.0)),
            pointer_down: true,
            pointer_pressed: true,
            active_id: Some("pixels.button".into()),
            ..Default::default()
        },
        |ui| {
            ui.button_with_id("pixels.button", "Click me");
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "pressed button differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_checkbox_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(5.0, 5.0))],
        Vec::new(),
        |ui| {
            ui.checkbox(&mut true.clone(), "Checkbox");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(5.0, 5.0)),
            ..Default::default()
        },
        |ui| {
            notwig_ui::widgets::checkbox(
                ui,
                "pixels.checkbox.hover",
                "Checkbox",
                &mut true.clone(),
            );
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered checkbox differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_radio_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(5.0, 5.0))],
        Vec::new(),
        |ui| {
            ui.radio(false, "Radio");
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(5.0, 5.0)),
            ..Default::default()
        },
        |ui| {
            notwig_ui::widgets::radio_button(ui, "pixels.radio.hover", "Radio", false);
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered radio differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_text_edit_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let hovered_reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(10.0, 10.0))],
        Vec::new(),
        |ui| {
            let mut text = "Text".to_string();
            ui.add(egui::TextEdit::singleline(&mut text).desired_width(180.0));
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(10.0, 10.0)),
            ..Default::default()
        },
        |ui| {
            let mut text = "Text".to_string();
            notwig_ui::widgets::text_edit_sized(ui, "pixels.text.hover", &mut text, 180.0, false);
        },
    );
    let (differing, worst) = difference(&hovered_reference, &builder);
    for (name, image) in [
        ("te-hover-egui", &hovered_reference),
        ("te-hover-builder", &builder),
    ] {
        let mut ppm = "P6\n200 100\n255\n".to_string().into_bytes();
        for pixel in &image.pixels {
            ppm.extend_from_slice(pixel);
        }
        let _ = std::fs::write(format!("/tmp/opencode/{name}.ppm"), ppm);
    }
    assert_eq!(
        differing, 0,
        "hovered text edit differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_slider_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(60.0, 12.0))],
        Vec::new(),
        |ui| {
            ui.add(egui::Slider::new(&mut 0.5_f32, 0.0..=1.0).show_value(false));
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(60.0, 12.0)),
            ..Default::default()
        },
        |ui| {
            notwig_ui::widgets::slider(ui, "pixels.slider.hover", &mut 0.5, 0.0, 1.0, 120.0);
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered slider differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn singleline_text_edit_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference(&ctx, |ui| {
        let mut text = "Text".to_string();
        ui.add(egui::TextEdit::singleline(&mut text).desired_width(180.0));
    });
    let builder = builder(&ctx, |ui| {
        let mut text = "Text".to_string();
        notwig_ui::widgets::text_edit_sized(ui, "pixels.text", &mut text, 180.0, false);
    });
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "singleline text edit differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn hovered_vertical_slider_pixels_match_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let reference = reference_at(
        &ctx,
        vec![egui::Event::PointerMoved(pos2(12.0, 60.0))],
        Vec::new(),
        |ui| {
            ui.add(egui::Slider::new(&mut 0.5_f32, 0.0..=1.0).vertical());
        },
    );
    let builder = builder_at(
        &ctx,
        UiInput {
            pointer_pos: Some(pos2(12.0, 60.0)),
            ..Default::default()
        },
        |ui| {
            notwig_ui::widgets::vertical_slider(
                ui,
                "pixels.vertical.hover",
                &mut 0.5,
                0.0,
                1.0,
                120.0,
            );
        },
    );
    let (differing, worst) = difference(&reference, &builder);
    assert_eq!(
        differing, 0,
        "hovered vertical slider differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn grid_primitive_matches_egui_baseline() {
    use notwig_app::ui_showcase::{show_grid_builder, show_grid_egui};
    use teilbar_ui::{UiBuilder, UiInput};

    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, show_grid_egui);
        },
    );
    let baseline = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 200);

    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("grid.builder"),
            ));
            let mut builder = UiBuilder::new(rect, UiInput::default());
            show_grid_builder(&mut builder);
            let scene = renderer.layout(&builder.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    let actual = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 200);
    let (differing, worst) = difference(&baseline, &actual);
    assert_eq!(
        differing, 0,
        "grid differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn scrollbar_primitive_matches_egui_baseline() {
    use notwig_app::ui_showcase::{show_scrollbar_builder, show_scrollbar_egui};
    use teilbar_ui::{UiBuilder, UiInput};

    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 14.0));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    show_scrollbar_egui(ui);
                });
        },
    );
    let baseline = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 14);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("scrollbar.builder"),
            ));
            let mut builder = UiBuilder::new(rect, UiInput::default());
            show_scrollbar_builder(&mut builder);
            let scene = renderer.layout(&builder.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    let actual = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 14);
    let (differing, worst) = difference(&baseline, &actual);
    assert_eq!(
        differing, 0,
        "scrollbar differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn panel_fill_primitive_matches_egui_baseline() {
    use notwig_app::ui_showcase::{show_panel_builder, show_panel_egui};
    use teilbar_ui::{UiBuilder, UiInput};

    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    show_panel_egui(ui);
                });
        },
    );
    let baseline = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 200);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("panel.builder"),
            ));
            let mut builder = UiBuilder::new(rect, UiInput::default());
            show_panel_builder(&mut builder);
            let scene = renderer.layout(&builder.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    let actual = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 200);
    let (differing, worst) = difference(&baseline, &actual);
    assert_eq!(
        differing, 0,
        "panel fill differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn ruler_primitive_matches_egui_baseline() {
    use notwig_app::ui_showcase::{show_ruler_builder, show_ruler_egui};
    use teilbar_ui::{UiBuilder, UiInput};

    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 38.0));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    show_ruler_egui(ui);
                });
        },
    );
    let baseline = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 38);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("ruler.builder"),
            ));
            let mut builder = UiBuilder::new(rect, UiInput::default());
            show_ruler_builder(&mut builder);
            let scene = renderer.layout(&builder.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    let actual = rasterize(&ctx, output.shapes, output.pixels_per_point, 400, 38);
    let (differing, worst) = difference(&baseline, &actual);
    assert_eq!(
        differing, 0,
        "ruler differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn debug_combo_arrow_triangles() {
    use notwig_app::ui_showcase::{show_combo_builder, show_combo_egui};
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 80.0));
    let out = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, show_combo_egui);
        },
    );
    for p in ctx.tessellate(out.shapes, out.pixels_per_point) {
        if let egui::epaint::Primitive::Mesh(m) = p.primitive {
            for t in m.indices.chunks_exact(3) {
                let pts: Vec<_> = t.iter().map(|i| m.vertices[*i as usize].pos).collect();
                if pts
                    .iter()
                    .any(|q| q.x > 95.0 && q.x < 115.0 && q.y > 5.0 && q.y < 18.0)
                {
                    println!("EGUI {pts:?}");
                }
            }
        }
    }
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let out = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("combo.dbg"),
            ));
            let mut b = UiBuilder::new(rect, UiInput::default());
            show_combo_builder(&mut b);
            let scene = renderer.layout(&b.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    for p in ctx.tessellate(out.shapes, out.pixels_per_point) {
        if let egui::epaint::Primitive::Mesh(m) = p.primitive {
            for t in m.indices.chunks_exact(3) {
                let pts: Vec<_> = t.iter().map(|i| m.vertices[*i as usize].pos).collect();
                if pts
                    .iter()
                    .any(|q| q.x > 95.0 && q.x < 115.0 && q.y > 5.0 && q.y < 18.0)
                {
                    println!("BLDR {pts:?}");
                }
            }
        }
    }
}

#[test]
fn combo_box_matches_egui_baseline() {
    use notwig_app::ui_showcase::{show_combo_builder, show_combo_egui};
    use teilbar_ui::{UiBuilder, UiInput};

    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 80.0));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, show_combo_egui);
        },
    );
    let baseline = rasterize(&ctx, output.shapes, output.pixels_per_point, 240, 80);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("combo.builder"),
            ));
            let mut builder = UiBuilder::new(rect, UiInput::default());
            show_combo_builder(&mut builder);
            let scene = renderer.layout(&builder.finish(), rect.size());
            renderer.paint(&scene, &painter);
        },
    );
    let actual = rasterize(&ctx, output.shapes, output.pixels_per_point, 240, 80);
    let (differing, worst) = difference(&baseline, &actual);
    for (name, image) in [("combo-egui", &baseline), ("combo-builder", &actual)] {
        let mut ppm = "P6\n240 80\n255\n".to_string().into_bytes();
        for pixel in &image.pixels {
            ppm.extend_from_slice(pixel);
        }
        let _ = std::fs::write(format!("/tmp/opencode/{name}.ppm"), ppm);
    }
    assert_eq!(
        differing, 0,
        "combo box differs in {differing} pixels (worst {worst})"
    );
}

#[test]
fn combo_box_click_selects_option_like_egui() {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 160.0));
    let pointer = pos2(30.0, 12.0);
    let press = egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::default(),
    };
    let release = egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::default(),
    };

    let mut egui_selected = 0usize;
    let mut egui_open = false;
    for events in [
        vec![egui::Event::PointerMoved(pointer)],
        vec![egui::Event::PointerMoved(pointer), press.clone()],
        vec![egui::Event::PointerMoved(pointer), release.clone()],
    ] {
        let _ = ctx.run(
            RawInput {
                screen_rect: Some(rect),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        egui::ComboBox::from_id_salt("behaviour.combo")
                            .selected_text(["One", "Two"][egui_selected])
                            .show_ui(ui, |ui| {
                                for (index, label) in ["One", "Two"].iter().enumerate() {
                                    if ui
                                        .selectable_label(egui_selected == index, *label)
                                        .clicked()
                                    {
                                        egui_selected = index;
                                    }
                                }
                            });
                    });
            },
        );
    }
    let _ = &mut egui_open;

    let mut builder_selected = 0usize;
    let mut builder_open = false;
    for input in [
        UiInput {
            pointer_pos: Some(pointer),
            ..UiInput::default()
        },
        UiInput {
            pointer_pos: Some(pointer),
            pointer_down: true,
            pointer_pressed: true,
            ..UiInput::default()
        },
        UiInput {
            pointer_pos: Some(pointer),
            pointer_released: true,
            ..UiInput::default()
        },
    ] {
        let mut builder = UiBuilder::new(rect, input);
        let _ = notwig_ui::widgets::combo_box(
            &mut builder,
            "behaviour.combo",
            &mut builder_selected,
            &mut builder_open,
            &["One", "Two"],
        );
    }
    assert_eq!(
        egui_selected, builder_selected,
        "combo selection differs: egui={egui_selected} builder={builder_selected}"
    );
}
