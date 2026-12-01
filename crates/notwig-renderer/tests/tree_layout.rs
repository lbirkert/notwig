use egui::Context;
use emath::{Rect, vec2};
use notwig_renderer::{Axis, Length, Padding, PlacedKind, Renderer, SizePolicy, UiNode};

fn renderer() -> Renderer {
    let context = Context::default();
    let _ = context.run(egui::RawInput::default(), |_| {});
    Renderer::new(context)
}

#[test]
fn column_places_children_with_padding_and_gap() {
    let root = UiNode::column(vec![
        UiNode::spacer(vec2(10.0, 20.0)),
        UiNode::spacer(vec2(30.0, 10.0)),
    ])
    .with_padding(Padding::same(5.0))
    .with_gap(4.0);

    let scene = renderer().layout(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size, vec2(100.0, 44.0));
    assert_eq!(scene.root.children[0].rect.min, emath::pos2(5.0, 5.0));
    assert_eq!(scene.root.children[0].rect.size(), vec2(10.0, 20.0));
    assert_eq!(scene.root.children[1].rect.min, emath::pos2(5.0, 29.0));
    assert_eq!(scene.root.children[1].rect.size(), vec2(30.0, 10.0));
}

#[test]
fn row_places_children_with_gap() {
    let root = UiNode::row(vec![
        UiNode::spacer(vec2(10.0, 20.0)),
        UiNode::spacer(vec2(30.0, 10.0)),
    ])
    .with_gap(6.0);

    let scene = renderer().layout(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size, vec2(46.0, 20.0));
    assert_eq!(scene.root.children[0].rect.min, emath::pos2(0.0, 0.0));
    assert_eq!(scene.root.children[1].rect.min, emath::pos2(16.0, 0.0));
}

#[test]
fn scroll_reports_content_larger_than_viewport() {
    let content = UiNode::column(vec![
        UiNode::spacer(vec2(10.0, 50.0)),
        UiNode::spacer(vec2(10.0, 50.0)),
    ])
    .with_gap(0.0);
    let root =
        UiNode::scroll(Axis::Vertical, content).with_size(SizePolicy::fixed(vec2(100.0, 60.0)));

    let scene = renderer().layout(&root, vec2(100.0, 60.0));
    let PlacedKind::Scroll { content_size, .. } = scene.root.kind else {
        panic!("expected scroll");
    };
    assert_eq!(scene.size, vec2(100.0, 60.0));
    assert_eq!(content_size.y, 100.0);
    assert_eq!(
        scene.root.children[0].clip_rect,
        Rect::from_min_size(emath::Pos2::ZERO, scene.size)
    );
}

#[test]
fn guest_leaf_is_visible_for_host_compositing() {
    let root = UiNode::column(vec![
        UiNode::label("Parent").with_size(SizePolicy::auto().height(Length::Fixed(20.0))),
        UiNode::guest_egui("waveform", vec2(80.0, 40.0)),
    ]);
    let scene = renderer().layout(&root, vec2(120.0, 120.0));
    let leaves: Vec<_> = scene.guest_leaves().collect();
    assert_eq!(leaves.len(), 1);
    assert_eq!(leaves[0].0, "waveform");
    assert_eq!(leaves[0].1.size(), vec2(80.0, 40.0));
}

#[test]
fn label_measurement_uses_egui_fonts() {
    let scene = renderer().layout(&UiNode::label("Hello"), vec2(200.0, 200.0));
    assert!(scene.size.x > 0.0);
    assert!(scene.size.y > 0.0);
}

#[test]
fn paint_tree_does_not_panic() {
    let root = UiNode::column(vec![
        UiNode::label("Label"),
        UiNode::button("Button"),
        UiNode::separator(),
        UiNode::spacer(vec2(4.0, 4.0)),
    ]);
    let renderer = renderer();
    let scene = renderer.layout(&root, vec2(200.0, 200.0));
    egui::__run_test_ui(|ui| {
        renderer.paint(&scene, ui.painter());
    });
}
