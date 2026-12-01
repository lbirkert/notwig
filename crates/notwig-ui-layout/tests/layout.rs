use emath::{Rect, vec2};
use notwig_ui_layout::{
    Axis, Length, Padding, PlacedKind, Scene, SizePolicy, TextMeasurer, UiFont, UiNode,
};

struct MockMeasurer;

impl TextMeasurer for MockMeasurer {
    fn measure(&self, text: &str, font: &UiFont, _wrap_width: f32) -> emath::Vec2 {
        vec2(text.chars().count() as f32 * font.size * 0.5, font.size)
    }
}

fn measure(root: &UiNode, available: emath::Vec2) -> Scene {
    Scene::layout(root, available, &MockMeasurer)
}

#[test]
fn column_places_children_with_padding_and_gap() {
    let root = UiNode::column(vec![
        UiNode::spacer(vec2(10.0, 20.0)),
        UiNode::spacer(vec2(30.0, 10.0)),
    ])
    .with_padding(Padding::same(5.0))
    .with_gap(4.0);

    let scene = measure(&root, vec2(100.0, 100.0));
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

    let scene = measure(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size, vec2(46.0, 20.0));
    assert_eq!(scene.root.children[0].rect.min, emath::pos2(0.0, 0.0));
    assert_eq!(scene.root.children[1].rect.min, emath::pos2(16.0, 0.0));
}

#[test]
fn stack_places_children_at_inner_origin() {
    let root = UiNode::stack(vec![
        UiNode::spacer(vec2(20.0, 10.0)),
        UiNode::spacer(vec2(10.0, 30.0)),
    ])
    .with_padding(Padding::same(2.0));

    let scene = measure(&root, vec2(100.0, 100.0));
    assert_eq!(scene.size, vec2(24.0, 34.0));
    assert_eq!(scene.root.children[0].rect.min, emath::pos2(2.0, 2.0));
    assert_eq!(scene.root.children[1].rect.min, emath::pos2(2.0, 2.0));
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

    let scene = measure(&root, vec2(100.0, 60.0));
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
    let scene = measure(&root, vec2(120.0, 120.0));
    let leaves: Vec<_> = scene.guest_leaves().collect();
    assert_eq!(leaves.len(), 1);
    assert_eq!(leaves[0].0, "waveform");
    assert_eq!(leaves[0].1.size(), vec2(80.0, 40.0));
}

#[test]
fn label_measurement_uses_text_measurer() {
    let scene = measure(&UiNode::label("Hello"), vec2(200.0, 200.0));
    assert_eq!(scene.size, vec2(35.0, 14.0));
}

#[test]
fn scene_round_trips_through_bitcode() {
    let root = UiNode::column(vec![
        UiNode::label("A"),
        UiNode::button_with_id("save", "Save"),
        UiNode::guest_egui("waveform", vec2(80.0, 40.0)),
    ]);
    let scene = measure(&root, vec2(200.0, 200.0));
    let encoded = bitcode::serialize(&scene).unwrap();
    let decoded: Scene = bitcode::deserialize(&encoded).unwrap();
    assert_eq!(decoded, scene);
}
