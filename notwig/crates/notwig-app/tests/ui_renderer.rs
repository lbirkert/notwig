use egui::Context;
use egui::emath::vec2;
use notwig_app::ui_renderer::Renderer;
use notwig_ext_core::ui_layout::{Length, Padding, PlacedKind, SizePolicy, UiNode};

fn renderer() -> Renderer {
    let context = Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    Renderer::new(context)
}

#[test]
fn renders_layout_core_scene_and_guest_leaves() {
    let root = UiNode::column(vec![
        UiNode::label("Layout core"),
        UiNode::button_with_id("save", "Save"),
        UiNode::guest_egui("waveform", vec2(80.0, 40.0)),
    ]);
    let renderer = renderer();
    let scene = renderer.layout(&root, vec2(200.0, 200.0));
    assert!(scene.size.x > 0.0);
    let leaves: Vec<_> = scene.guest_leaves().collect();
    assert_eq!(leaves.len(), 1);
    assert_eq!(leaves[0].0, "waveform");
    egui::__run_test_ui(|ui| {
        renderer.paint(&scene, ui.painter());
    });
}

#[test]
fn layout_core_padding_and_gap_are_preserved() {
    let root = UiNode::column(vec![
        UiNode::spacer(vec2(10.0, 20.0)),
        UiNode::spacer(vec2(30.0, 10.0)),
    ])
    .with_padding(Padding::same(5.0))
    .with_gap(4.0);
    let scene = renderer().layout(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size, vec2(100.0, 44.0));
    assert_eq!(scene.root.children[0].rect.min, egui::emath::pos2(5.0, 5.0));
    assert_eq!(
        scene.root.children[1].rect.min,
        egui::emath::pos2(5.0, 29.0)
    );
}

#[test]
fn scroll_keeps_content_larger_than_viewport() {
    let content = UiNode::column(vec![
        UiNode::spacer(vec2(10.0, 50.0)),
        UiNode::spacer(vec2(10.0, 50.0)),
    ])
    .with_gap(0.0);
    let root = UiNode::scroll(notwig_ext_core::ui_layout::Axis::Vertical, content)
        .with_size(SizePolicy::fixed(vec2(100.0, 60.0)));
    let scene = renderer().layout(&root, vec2(100.0, 60.0));
    let PlacedKind::Scroll { content_size, .. } = scene.root.kind else {
        panic!("expected scroll");
    };
    assert_eq!(content_size.y, 100.0);
    assert_eq!(
        scene.root.children[0].clip_rect,
        egui::emath::Rect::from_min_size(egui::emath::Pos2::ZERO, scene.size)
    );
}

#[test]
fn label_measurement_uses_host_fonts() {
    let scene = renderer().layout(&UiNode::label("Hello"), vec2(200.0, 200.0));
    assert!(scene.size.x > 0.0);
    assert!(scene.size.y > 0.0);
}

#[test]
fn explicit_sizing_is_honored() {
    let root =
        UiNode::spacer(vec2(1.0, 1.0)).with_size(SizePolicy::auto().height(Length::Fixed(30.0)));
    let scene = renderer().layout(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size.y, 30.0);
}
