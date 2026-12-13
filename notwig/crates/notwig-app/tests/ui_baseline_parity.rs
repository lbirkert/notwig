//! Pixel parity between the `UiBuilder` shell and the pre-rewrite baseline.
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(clippy::default_trait_access)]
#![allow(
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::similar_names
)]

use egui::{RawInput, Rect, pos2, vec2};
use notwig_core::ids::{DeviceChain, Track};
use notwig_core::{Id, Meta, ProjectDoc, SampleRate};
use notwig_ext_core::{AppDocumentEp, AppUiState, block_on};
use teilbar_ui::{UiBuilder, UiHost};

fn seed_runtime_slices(cx: &notwig_ext_core::ExtensionContext) {
    let seed = |name: &str, result: Result<(), notwig_ext_core::ExtensionError>| {
        result.unwrap_or_else(|error| panic!("seed {name}: {error}"));
    };
    seed(
        "transport",
        block_on(
            cx.extension(notwig_ext_core::AppTransportEp)
                .set(Default::default()),
        ),
    );
    seed(
        "meters",
        block_on(
            cx.extension(notwig_ext_core::AppMetersEp)
                .set(Default::default()),
        ),
    );
    seed(
        "audio files",
        block_on(
            cx.extension(notwig_ext_core::AppAudioFilesEp)
                .set(Default::default()),
        ),
    );
    seed(
        "audio settings",
        block_on(
            cx.extension(notwig_ext_core::AppAudioSettingsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "engine",
        block_on(
            cx.extension(notwig_ext_core::AppEngineEp)
                .set(Default::default()),
        ),
    );
    seed(
        "dsp",
        block_on(
            cx.extension(notwig_ext_core::AppDspEp)
                .set(Default::default()),
        ),
    );
    seed(
        "project",
        block_on(
            cx.extension(notwig_ext_core::AppProjectEp)
                .set(Default::default()),
        ),
    );
    seed(
        "recording takes",
        block_on(
            cx.extension(notwig_ext_core::AppRecordingTakesEp)
                .set(Default::default()),
        ),
    );
    seed(
        "clipboard",
        block_on(
            cx.extension(notwig_ext_core::AppClipboardEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extensions",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extension icons",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionIconsEp)
                .set(Default::default()),
        ),
    );
    seed(
        "extension index",
        block_on(
            cx.extension(notwig_ext_core::AppExtensionIndexEp)
                .set(Default::default()),
        ),
    );
}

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

fn id<T>(n: u128) -> Id<T> {
    Id::from_uuid(uuid::Uuid::from_u128(n))
}

fn render_current_size(width: f32, height: f32, pw: usize, ph: usize) -> Vec<u8> {
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    // epaint installs configured fonts on the first frame.
    let _ = ctx.run(RawInput::default(), |_| {});
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height));
    let doc = ProjectDoc::new_template(
        Meta {
            name: "Baseline".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        id::<Track>(1),
        id::<DeviceChain>(100),
    )
    .unwrap();
    let state = AppUiState::default();
    let ext_runtime = teilbar::Runtime::builder(teilbar::RuntimeConfig::default())
        .add_internal(notwig_ext_core::PACK, notwig_ext_core::build)
        .build()
        .expect("runtime");
    let cx = ext_runtime.context();
    block_on(cx.extension(AppDocumentEp).set(doc.clone())).expect("seed document");
    seed_runtime_slices(&cx);
    seed_ui_state(&cx, state);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
            let input = UiHost::input(ctx);
            let builder = UiBuilder::new(rect, input);
            let builder =
                block_on(cx.extension(notwig_ext_core::AppEp).draw(builder)).expect("draw");
            let scene = renderer.layout(&builder.finish(), rect.size());
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("baseline.current"),
            ));
            renderer.paint(&scene, &painter);
        },
    );
    let image = rasterize(&ctx, output.shapes, output.pixels_per_point, pw, ph);
    let mut ppm = format!("P6\n{pw} {ph}\n255\n").into_bytes();
    for pixel in image.pixels {
        ppm.extend_from_slice(&pixel);
    }
    ppm
}

#[test]
#[ignore = "UiBuilder port in progress"]
fn current_ui_matches_pre_extension_baseline() {
    const HEADER: &str = "P6\n480 300\n255\n";
    let expected = include_bytes!("fixtures/baseline-ui.ppm");
    let actual = render_current();
    assert!(expected.starts_with(HEADER.as_bytes()));
    assert!(actual.starts_with(HEADER.as_bytes()));
    let expected = &expected[HEADER.len()..];
    let actual = &actual[HEADER.len()..];
    assert_eq!(expected.len(), actual.len());
    let mut differing = 0;
    let mut worst = 0u8;
    for (before, after) in expected.iter().zip(actual) {
        let delta = before.abs_diff(*after);
        if delta > 0 {
            differing += 1;
            worst = worst.max(delta);
        }
    }
    assert_eq!(
        differing, 0,
        "{differing} bytes differ, worst delta {worst}"
    );
}

#[test]
fn capture_current_builder_ui() {
    std::fs::write("/tmp/opencode/current-builder-large.ppm", render_current()).unwrap();
}

fn render_current() -> Vec<u8> {
    render_current_size(480.0, 300.0, 480, 300)
}

fn render_current_large() -> Vec<u8> {
    render_current_size(1200.0, 800.0, 1200, 800)
}

#[test]
#[ignore = "UiBuilder port in progress"]
fn current_large_ui_matches_pre_extension_baseline() {
    const HEADER: &str = "P6\n1200 800\n255\n";
    let expected = include_bytes!("fixtures/baseline-large.ppm");
    let actual = render_current_large();
    assert!(expected.starts_with(HEADER.as_bytes()));
    assert!(actual.starts_with(HEADER.as_bytes()));
    let expected = &expected[HEADER.len()..];
    let actual = &actual[HEADER.len()..];
    assert_eq!(expected.len(), actual.len());
    let mut differing = 0;
    let mut worst = 0u8;
    for (before, after) in expected.iter().zip(actual) {
        let delta = before.abs_diff(*after);
        if delta > 0 {
            differing += 1;
            worst = worst.max(delta);
        }
    }
    assert_eq!(
        differing, 0,
        "{differing} bytes differ, worst delta {worst}"
    );
}

#[test]
fn capture_current_builder_large_ui() {
    std::fs::write(
        "/tmp/opencode/current-builder-large.ppm",
        render_current_large(),
    )
    .unwrap();
}

/// Reports differing pixels per panel so parity work can proceed panel by panel.
#[test]
fn report_per_panel_pixel_differences() {
    const HEADER: &str = "P6\n480 300\n255\n";
    let expected = include_bytes!("fixtures/baseline-ui.ppm");
    let actual = render_current();
    let expected = &expected[HEADER.len()..];
    let actual = &actual[HEADER.len()..];

    let panels = [
        ("app_bar", 0, 0, 480, 28),
        ("top_bar", 0, 28, 480, 38),
        ("sidebar", 0, 66, 125, 195),
        ("arranger", 125, 66, 355, 195),
        ("status_bar", 0, 260, 480, 40),
    ];
    for (name, x, y, w, h) in panels {
        let mut differing = 0usize;
        for row in y..y + h {
            for col in x..x + w {
                let i = (row * 480 + col) * 3;
                if expected[i..i + 3] != actual[i..i + 3] {
                    differing += 1;
                }
            }
        }
        println!("panel {name}: {differing} differing pixels of {}", w * h);
    }
}

/// Diagnostic: dump tessellated triangles of the current `UiBuilder` UI.
#[test]
fn capture_current_triangles() {
    const W: f32 = 480.0;
    const H: f32 = 300.0;
    let ctx = egui::Context::default();
    notwig_ext_core::configure(&ctx);
    let _ = ctx.run(RawInput::default(), |_| {});
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(W, H));
    let doc = ProjectDoc::new_template(
        Meta {
            name: "Baseline".into(),
            created_utc: 0,
            modified_utc: 0,
            sample_rate: SampleRate::DEFAULT,
            tempo_bpm: 120.0,
            time_sig_num: 4,
            time_sig_den: 4,
        },
        id::<Track>(1),
        id::<DeviceChain>(100),
    )
    .unwrap();
    let state = AppUiState::default();
    let ext_runtime = teilbar::Runtime::builder(teilbar::RuntimeConfig::default())
        .add_internal(notwig_ext_core::PACK, notwig_ext_core::build)
        .build()
        .unwrap();
    let cx = ext_runtime.context();
    block_on(cx.extension(AppDocumentEp).set(doc.clone())).expect("seed document");
    seed_runtime_slices(&cx);
    seed_ui_state(&cx, state);
    let renderer = notwig_ui::Renderer::new(ctx.clone());
    let output = ctx.run(
        RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        },
        |ctx| {
            notwig_ext_core::update_ui_assets(ctx.pixels_per_point());
            let builder = UiBuilder::new(rect, UiHost::input(ctx));
            let builder = block_on(cx.extension(notwig_ext_core::AppEp).draw(builder)).unwrap();
            let scene = renderer.layout(&builder.finish(), rect.size());
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Background,
                egui::Id::new("tri.current"),
            ));
            renderer.paint(&scene, &painter);
        },
    );
    let primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
    let mut lines = Vec::new();
    for p in primitives {
        if let egui::epaint::Primitive::Mesh(mesh) = p.primitive {
            for tri in mesh.indices.chunks_exact(3) {
                let (a, b, c) = (
                    mesh.vertices[tri[0] as usize],
                    mesh.vertices[tri[1] as usize],
                    mesh.vertices[tri[2] as usize],
                );
                lines.push(format!(
                    "{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:02x}{:02x}{:02x}{:02x} clip={:.0},{:.0}-{:.0},{:.0}",
                    a.pos.x, a.pos.y, b.pos.x, b.pos.y, c.pos.x, c.pos.y,
                    a.color.r(), a.color.g(), a.color.b(), a.color.a(),
                    p.clip_rect.min.x, p.clip_rect.min.y, p.clip_rect.max.x, p.clip_rect.max.y,
                ));
            }
        }
    }
    std::fs::write("/tmp/opencode/current-triangles.txt", lines.join("\n")).unwrap();
    println!("dumped {} triangles", lines.len());
}

/// Reports pixel differences per top-bar control region.
#[test]
fn report_topbar_control_differences() {
    const HEADER: &str = "P6\n480 300\n255\n";
    let expected = include_bytes!("fixtures/baseline-ui.ppm");
    let actual = render_current();
    let expected = &expected[HEADER.len()..];
    let actual = &actual[HEADER.len()..];
    let regions = [
        ("file", 0, 80),
        ("transport", 80, 256),
        ("engine", 256, 360),
        ("tempo_time", 360, 480),
    ];
    for (name, x0, x1) in regions {
        let mut differing = 0usize;
        for y in 28..66 {
            for x in x0..x1 {
                let i = (y * 480 + x) * 3;
                if (0..3).any(|c| expected[i + c].abs_diff(actual[i + c]) > 2) {
                    differing += 1;
                }
            }
        }
        println!(
            "control {name}: {differing} differing pixels of {}",
            (x1 - x0) * 38
        );
    }
}
fn seed_ui_state(cx: &notwig_ext_core::ExtensionContext, state: notwig_ext_core::AppUiState) {
    let seed = |name: &str, result: Result<(), notwig_ext_core::ExtensionError>| {
        result.unwrap_or_else(|error| panic!("seed {name}: {error}"));
    };
    seed(
        "shell",
        block_on(cx.extension(notwig_ext_core::AppShellEp).set(state.shell)),
    );
    seed(
        "timeline",
        block_on(
            cx.extension(notwig_ext_core::AppTimelineEp)
                .set(state.timeline),
        ),
    );
    seed(
        "editors",
        block_on(
            cx.extension(notwig_ext_core::AppEditorEp)
                .set(state.editors),
        ),
    );
    seed(
        "commands",
        block_on(
            cx.extension(notwig_ext_core::AppCommandEp)
                .set(state.commands),
        ),
    );
    seed(
        "settings",
        block_on(
            cx.extension(notwig_ext_core::AppSettingsEp)
                .set(state.settings),
        ),
    );
    seed(
        "render",
        block_on(cx.extension(notwig_ext_core::AppRenderEp).set(state.render)),
    );
    seed(
        "project_picker",
        block_on(
            cx.extension(notwig_ext_core::AppProjectPickerEp)
                .set(state.project_picker),
        ),
    );
    seed(
        "analyzer",
        block_on(
            cx.extension(notwig_ext_core::AppAnalyzerEp)
                .set(state.analyzer),
        ),
    );
    seed(
        "debug",
        block_on(cx.extension(notwig_ext_core::AppDebugEp).set(state.debug)),
    );
}
