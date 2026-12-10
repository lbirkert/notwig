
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
