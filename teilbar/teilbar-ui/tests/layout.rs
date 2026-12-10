#[test]
fn fixed_size_pins_builder_height() {
    let mut builder = teilbar_ui::UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0)),
        teilbar_ui::UiInput::default(),
    );
    let mut row = builder.row(0.0, teilbar_ui::ui_layout::Padding::ZERO);
    row.set_fixed_size(egui::vec2(200.0, 24.0));
    for _ in 0..10 {
        row.label("oversized content");
    }
    row.set_min_size(egui::vec2(200.0, 24.0));
    builder.add(row);
    let scene = builder.scene(egui::vec2(200.0, 100.0));
    assert_eq!(scene.size.y, 24.0);
}

#[test]
fn child_overlay_is_translated_into_parent_space() {
    use teilbar_ui::ui_layout::{PlacedKind, PlacedNode};

    fn find_label(node: &PlacedNode) -> Option<egui::Rect> {
        if let PlacedKind::Label { text, .. } = &node.kind
            && text == "overlay"
        {
            return Some(node.rect);
        }
        node.children.iter().find_map(find_label)
    }

    let mut b = teilbar_ui::UiBuilder::new(
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0)),
        teilbar_ui::UiInput::default(),
    );
    let mut row = b.row(0.0, teilbar_ui::ui_layout::Padding::ZERO);
    row.label("advance");
    let mut child = row.child();
    let mut label = child.stack(teilbar_ui::ui_layout::Padding::ZERO);
    label.label("overlay");
    child.overlay(
        label,
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(60.0, 20.0)),
    );
    let _ = row.add_with_response(child, "overlay.child");
    b.add(row);
    let ctx = egui::Context::default();
    let renderer = teilbar_ui::Renderer::new(ctx);
    let scene = renderer.layout(&b.finish(), egui::vec2(200.0, 100.0));
    let rect = find_label(&scene.root).expect("overlay label");
    assert!(rect.min.x >= 40.0, "overlay not translated: {rect:?}");
}
