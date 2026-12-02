use egui::emath::{Pos2, Rect, vec2};
use notwig_ext_api::UiBuilder;

fn root(size: egui::emath::Vec2) -> UiBuilder {
    UiBuilder::new(Rect::from_min_size(Pos2::ZERO, size))
}

#[test]
fn child_is_constrained_and_parent_adds_its_size() {
    let mut parent = root(vec2(200.0, 100.0));
    let mut child = parent.child();
    child.spacer(vec2(80.0, 40.0));
    let child_size = child.size();
    assert_eq!(child_size, vec2(80.0, 40.0));

    parent.add(child);
    assert_eq!(parent.size(), vec2(80.0, 40.0));
}

#[test]
fn nested_children_expand_the_parent() {
    let mut parent = root(vec2(100.0, 100.0));
    let mut child = parent.child();
    let mut grandchild = child.child();
    grandchild.spacer(vec2(120.0, 30.0));
    child.add(grandchild);
    parent.add(child);

    assert_eq!(parent.size(), vec2(120.0, 30.0));
}

#[test]
fn labels_use_the_guest_layout_engine() {
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Child");
    assert!(builder.size().x > 0.0);
    assert!(builder.size().y > 0.0);
}

#[test]
fn builder_round_trips_through_bitcode() {
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Before");
    let child = builder.child();
    let encoded = bitcode::serialize(&(builder, child)).unwrap();
    let (mut builder, child): (UiBuilder, UiBuilder) = bitcode::deserialize(&encoded).unwrap();
    builder.add(child);
    builder.label("After");
    assert!(builder.size().y > 0.0);
}

#[test]
fn column_and_row_layout_children_into_the_parent() {
    let mut parent = root(vec2(200.0, 200.0));
    let mut column = parent.column(4.0, notwig_ui::ui_layout::Padding::same(2.0));
    column.label("A");
    let mut row = column.row(3.0, notwig_ui::ui_layout::Padding::ZERO);
    row.spacer(vec2(10.0, 10.0));
    row.spacer(vec2(20.0, 10.0));
    column.add(row);
    parent.add(column);
    let size = parent.size();
    assert!(size.x >= 32.0);
    assert!(size.y >= 24.0);
}

#[test]
fn assets_update_the_guest_layout_engine() {
    let assets = notwig_ext_api::UiAssets {
        version: 1,
        pixels_per_point: 1.0,
        theme: notwig_ext_api::ThemeSnapshot::default(),
        fonts: Vec::new(),
        families: Vec::new(),
    };
    notwig_ext_api::update_assets(assets);
    let mut builder = root(vec2(200.0, 200.0));
    builder.label("Assets");
    assert!(builder.size().x > 0.0);
}
