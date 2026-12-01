use emath::{Rect, Vec2, pos2, vec2};
use notwig_renderer::{Direction, Layout, LayoutUi, Spacing};

fn to_egui_layout(layout: Layout) -> egui::Layout {
    egui::Layout {
        main_dir: match layout.main_dir {
            Direction::LeftToRight => egui::Direction::LeftToRight,
            Direction::RightToLeft => egui::Direction::RightToLeft,
            Direction::TopDown => egui::Direction::TopDown,
            Direction::BottomUp => egui::Direction::BottomUp,
        },
        main_wrap: layout.main_wrap,
        main_align: layout.main_align,
        main_justify: layout.main_justify,
        cross_align: layout.cross_align,
        cross_justify: layout.cross_justify,
    }
}

fn compare_allocate_space(layout: Layout, rect: Rect, spacing: Vec2, sizes: &[Vec2]) {
    let mut ours = LayoutUi::new(rect, layout, Spacing::new(spacing));
    let ours_rects: Vec<Rect> = sizes
        .iter()
        .map(|size| ours.allocate_space(*size))
        .collect();

    let egui_rects = std::cell::RefCell::new(Vec::new());
    egui::__run_test_ui(|ui| {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(to_egui_layout(layout)),
        );
        child.spacing_mut().item_spacing = spacing;
        for size in sizes {
            egui_rects.borrow_mut().push(child.allocate_space(*size).1);
        }
    });

    assert_eq!(ours_rects, egui_rects.into_inner());
}

#[test]
fn vertical_layout_matches_egui() {
    compare_allocate_space(
        Layout::top_down(emath::Align::LEFT),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 300.0)),
        vec2(8.0, 3.0),
        &[vec2(50.0, 20.0), vec2(30.0, 40.0), vec2(200.0, 10.0)],
    );
}

#[test]
fn horizontal_layout_matches_egui() {
    compare_allocate_space(
        Layout::left_to_right(emath::Align::Center),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 60.0)),
        vec2(4.0, 2.0),
        &[vec2(20.0, 10.0), vec2(30.0, 20.0), vec2(10.0, 40.0)],
    );
}

#[test]
fn justified_vertical_layout_matches_egui() {
    compare_allocate_space(
        Layout::top_down_justified(emath::Align::LEFT),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 300.0)),
        vec2(8.0, 3.0),
        &[vec2(50.0, 20.0), vec2(30.0, 40.0)],
    );
}

#[test]
fn wrapping_horizontal_layout_matches_egui() {
    compare_allocate_space(
        Layout::left_to_right(emath::Align::TOP).with_main_wrap(true),
        Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 200.0)),
        vec2(5.0, 4.0),
        &[vec2(40.0, 10.0), vec2(40.0, 20.0), vec2(40.0, 30.0)],
    );
}

#[test]
fn exact_size_allocation_matches_egui() {
    let layout = Layout::top_down_justified(emath::Align::LEFT);
    let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(210.0, 320.0));
    let spacing = vec2(8.0, 3.0);
    let sizes = [vec2(50.0, 20.0), vec2(30.0, 40.0)];

    let mut ours = LayoutUi::new(rect, layout, Spacing::new(spacing));
    let ours_rects: Vec<Rect> = sizes
        .iter()
        .map(|size| ours.allocate_exact_size(*size))
        .collect();

    let egui_rects = std::cell::RefCell::new(Vec::new());
    egui::__run_test_ui(|ui| {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(to_egui_layout(layout)),
        );
        child.spacing_mut().item_spacing = spacing;
        for size in sizes {
            egui_rects
                .borrow_mut()
                .push(child.allocate_exact_size(size, egui::Sense::hover()).0);
        }
    });

    assert_eq!(ours_rects, egui_rects.into_inner());
}
